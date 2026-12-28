use super::*;
fn credential(e: &FormEvent, kind: &str) -> Credential {
    Credential {
        id: id(),
        kind: kind.into(),
        name: value(e, "name").trim().into(),
        secret: value(e, "secret"),
        passphrase: value(e, "passphrase"),
        public_key: String::new(),
    }
}
fn backup(mut cx: Cx, restore: bool, pass: Zeroizing<String>) {
    cx.busy.set(true);
    spawn(async move {
        let pick = rfd::AsyncFileDialog::new().add_filter("Vesper ZIP", &["zip"]);
        let file = if restore {
            pick.pick_file().await
        } else {
            pick.set_file_name("Vesper-backup.zip").save_file().await
        };
        if let Some(file) = file {
            let path = file.path().to_owned();
            if restore {
                match worker(move || storage::import(&path, &pass)).await {
                    Ok(v) => {
                        if cx.commit(|data| *data = v) {
                            cx.tabs.write().clear();
                            cx.current.set(String::new());
                            cx.go("all_hosts");
                            cx.show(Dialog::None);
                            cx.msg("restore_done");
                        }
                    }
                    Err(_) => cx.msg("operation_failed"),
                }
            } else {
                let data = cx.vault.peek().clone();
                if worker(move || storage::export(&path, data, &pass))
                    .await
                    .is_ok()
                {
                    cx.show(Dialog::None);
                    cx.msg("backup_done")
                } else {
                    cx.msg("operation_failed")
                }
            }
        }
        cx.busy.set(false);
    });
}
fn vault_password(mut cx: Cx, enable: bool, pass: Zeroizing<String>) {
    // The store stays in its signal (shared Arc) for the whole operation.
    // Taking it out flipped the app to the unlock screen, unmounted this
    // dialog and cancelled the async task, leaving "Working..." forever.
    let Some(store) = cx.store.peek().clone() else {
        cx.msg("operation_failed");
        return;
    };
    let mut data = cx.vault.peek().clone();
    data.preferences.vault_password = enable;
    cx.busy.set(true);
    spawn(async move {
        let result = worker(move || {
            let mut store = store
                .lock()
                .map_err(|_| anyhow::anyhow!("operation_failed"))?;
            if enable {
                store.rekey(&data, Some(pass.as_str()))?;
            } else {
                // Disabling requires the current passphrase first.
                storage::verify_password(store.path(), &pass)
                    .map_err(|_| anyhow::anyhow!("wrong_passphrase"))?;
                store.rekey(&data, None)?;
            }
            Ok(())
        })
        .await;
        cx.busy.set(false);
        match result {
            Ok(()) => {
                // Commit the preference against current data so concurrent
                // session records are preserved and the file agrees.
                if cx.commit(|v| v.preferences.vault_password = enable) {
                    cx.show(Dialog::None);
                    cx.msg(if enable {
                        "vault_password_enabled"
                    } else {
                        "vault_password_disabled"
                    });
                }
            }
            Err(e) if e.to_string() == "wrong_passphrase" => cx.msg("wrong_passphrase"),
            Err(_) => cx.msg("operation_failed"),
        }
    });
}
fn confirm(mut cx: Cx, kind: &str, k: &str) -> bool {
    match kind {
        "lock" => cx.lock(),
        "close" => cx.close(k),
        "all" => {
            cx.tabs.write().clear();
            cx.go("all_hosts");
        }
        "activity" => return cx.commit(|v| v.events.clear()),
        "pin" => {
            if cx.tabs.peek().iter().any(|t| t.login.host.endpoint() == k) {
                cx.msg("Disconnect this host before forgetting its key.");
                return false;
            }
            return cx.commit(|v| v.pins.retain(|p| p.endpoint != k));
        }
        "group" => {
            return cx.commit(|v| {
                v.groups.retain(|g| g != k);
                for h in &mut v.hosts {
                    if h.group == k {
                        h.group.clear()
                    }
                }
            }) && {
                cx.go("all_hosts");
                true
            };
        }
        "credential" => {
            return cx.commit(|v| {
                v.credentials.retain(|c| c.id != k);
                for h in &mut v.hosts {
                    if h.credential_id.as_deref() == Some(k) {
                        h.credential_id = None;
                    }
                }
            });
        }
        "snippet" => return cx.commit(|v| v.snippets.retain(|s| s.id != k)),
        "host" => return cx.commit(|v| v.hosts.retain(|h| h.id != k)),
        _ => return false,
    }
    true
}
fn submit(mut cx: Cx, d: Dialog, e: FormEvent) -> anyhow::Result<()> {
    use anyhow::ensure;
    let field = |k: &str| value(&e, k).trim().to_string();
    let name = field("name");
    let kind = field("kind");
    let ok = match d {
        Dialog::None | Dialog::Public(_) => true,
        Dialog::Confirm(kind, key) => confirm(cx, kind, &key),
        Dialog::Host(mut h) => {
            h.name = name;
            h.address = field("address");
            h.port = field("port").parse()?;
            h.os = field("os");
            h.user = field("user");
            h.notes = field("notes");
            h.group = field("group");
            let cid = field("credential");
            h.credential_id = (!cid.is_empty()).then_some(cid);
            if h.name.is_empty() {
                h.name = h.address.clone();
            }
            ensure!(h.valid());
            let pass = value(&e, "password");
            cx.commit(|v| {
                if !pass.is_empty() {
                    let c = Credential {
                        id: id(),
                        name: format!("{} · {}", h.label(true), h.user),
                        kind: "PASSWORD".into(),
                        secret: pass,
                        passphrase: String::new(),
                        public_key: String::new(),
                    };
                    h.credential_id = Some(c.id.clone());
                    v.credentials.push(c);
                }
                v.upsert(h);
            })
        }
        Dialog::Connect(host) => {
            let h = if let Some(h) = host {
                h
            } else {
                Host::parse(&field("endpoint"))?
            };
            let cred = if kind == "SAVED" {
                cx.vault
                    .peek()
                    .credentials
                    .iter()
                    .find(|c| c.id == field("credential"))
                    .cloned()
                    .ok_or_else(|| anyhow::anyhow!("credential"))?
            } else {
                credential(&e, &kind)
            };
            ensure!(kind == "AGENT" || !cred.secret.is_empty());
            cx.start(Login {
                host: h,
                cred,
                pin: None,
            });
            true
        }
        Dialog::Group => {
            ensure!(!name.is_empty() && !cx.vault.peek().groups.contains(&name));
            cx.commit(|v| v.groups.push(name))
        }
        Dialog::Credential(key) => {
            ensure!(!name.is_empty());
            let mut c = credential(&e, &kind);
            if !key.is_empty() {
                let old = cx
                    .vault
                    .peek()
                    .credentials
                    .iter()
                    .find(|c| c.id == key)
                    .cloned()
                    .ok_or_else(|| anyhow::anyhow!("credential"))?;
                c.id = key;
                if c.secret.is_empty() && c.kind == old.kind {
                    c.secret = old.secret.clone();
                    c.public_key = old.public_key.clone();
                    if c.passphrase.is_empty() {
                        c.passphrase = old.passphrase.clone();
                    }
                }
            }
            ensure!(!c.secret.is_empty());
            cx.commit(|v| {
                v.credentials.retain(|o| o.id != c.id);
                v.credentials.push(c)
            })
        }
        Dialog::Key => {
            ensure!(!name.is_empty());
            cx.busy.set(true);
            spawn(async move {
                let out = worker(move || storage::generate(name)).await;
                cx.busy.set(false);
                if let Ok(c) = out {
                    let pk = c.public_key.clone();
                    if cx.commit(|v| v.credentials.push(c)) {
                        cx.show(Dialog::Public(pk));
                    }
                } else {
                    cx.msg("operation_failed")
                }
            });
            false
        }
        Dialog::Snippet(s) => {
            let command = value(&e, "command");
            ensure!(!name.is_empty() && !command.trim().is_empty() && command.len() <= 32768);
            let key = if s.id.is_empty() { id() } else { s.id };
            cx.commit(|v| {
                v.snippets.retain(|s| s.id != key);
                v.snippets.push(Snippet {
                    id: key,
                    name,
                    command,
                })
            })
        }
        Dialog::Run(s) => {
            let key = field("target");
            let mut text = s.command;
            if field("action") == "run" {
                text.push('\r');
            }
            let tx = cx
                .tabs
                .peek()
                .iter()
                .find(|t| t.key == key && t.status == "connected")
                .and_then(|t| t.tx.clone())
                .ok_or_else(|| anyhow::anyhow!("closed"))?;
            tx.try_send(Input::Data(Zeroizing::new(text.into_bytes())))
                .map_err(|_| anyhow::anyhow!("busy"))?;
            cx.open(key);
            true
        }
        Dialog::Vault(enable) => {
            let pass = Zeroizing::new(value(&e, "pass"));
            if enable && (pass.chars().count() < 12 || pass.as_str() != value(&e, "confirm")) {
                cx.msg("Use matching passphrases of at least 12 characters.");
                return Ok(());
            }
            vault_password(cx, enable, pass);
            false
        }
        Dialog::Backup(restore) => {
            let pass = Zeroizing::new(value(&e, "pass"));
            if !restore && (pass.chars().count() < 12 || pass.as_str() != value(&e, "confirm")) {
                cx.msg("Use matching passphrases of at least 12 characters.");
                return Ok(());
            }
            backup(cx, restore, pass);
            false
        }
    };
    if ok {
        cx.show(Dialog::None);
    }
    Ok(())
}
#[component]
pub(super) fn Modal() -> Element {
    let cx = use_cx();
    let d = (cx.dialog)();
    let send = d.clone();
    let data = cx.vault.read();
    let existing = if let Dialog::Credential(ref k) = d {
        data.credentials.iter().find(|c| c.id == *k)
    } else {
        None
    };
    let mut kind = use_signal(|| {
        existing
            .map(|c| c.kind.clone())
            .unwrap_or("PASSWORD".into())
    });
    let mut show = use_signal(|| false);
    let mut secret_text = use_signal(String::new);
    let mut key_file = use_signal(String::new);
    let (title, action) = match &d {
        Dialog::None => return rsx! {},
        Dialog::Host(h) => (
            if h.address.is_empty() {
                "new_host"
            } else {
                "edit_host"
            },
            "save",
        ),
        Dialog::Connect(_) => ("quick_connect", "connect"),
        Dialog::Group => ("new_group", "save"),
        Dialog::Credential(k) => (
            if k.is_empty() {
                "new_credential"
            } else {
                "edit"
            },
            "save",
        ),
        Dialog::Snippet(s) => (
            if s.id.is_empty() {
                "new_snippet"
            } else {
                "edit"
            },
            "save",
        ),
        Dialog::Key => ("generate_key", "generate_key"),
        Dialog::Confirm(k, _) => (
            "confirm",
            match *k {
                "pin" => "forget",
                "lock" => "lock_vault",
                "close" | "all" => "disconnect",
                _ => "delete",
            },
        ),
        Dialog::Backup(r) => (if *r { "restore" } else { "backup" }, "choose_file"),
        Dialog::Vault(enable) => (
            if *enable {
                "set_vault_password"
            } else {
                "vault_password"
            },
            "confirm",
        ),
        Dialog::Public(_) => ("Public key", "close"),
        Dialog::Run(_) => ("snippets", "confirm"),
    };
    let destructive = matches!(d, Dialog::Confirm(..) | Dialog::Backup(true));
    let login = matches!(d, Dialog::Connect(_));
    let field = |k: &str, n: &str, initial: &str| {
        rsx! {
            label {
                "{cx.t(k)}"
                input { name: n, value: initial, maxlength: "512" }
            }
        }
    };
    let credentials = |current: &str, allow_empty: bool| {
        rsx! {
            label {
                "{cx.t(\"credential\")}"
                select { name: "credential", value: current,
                    if allow_empty {
                        option { value: "", "{cx.t(\"none\")}" }
                    }
                    for c in &data.credentials {
                        option { value: "{c.id}", selected: c.id == current, "{c.name}" }
                    }
                }
            }
        }
    };
    rsx! {
        div { class: "veil",
            div { class: "modal", role: "dialog", "aria-modal": "true",
                div { class: "line",
                    h2 { "{cx.t(title)}" }
                    div { class: "push" }
                    Action {
                        icon: "x",
                        title: cx.t("close"),
                        onclick: move |_| cx.show(Dialog::None),
                    }
                }
                form {
                    autocomplete: "off",
                    onsubmit: move |e| {
                        e.prevent_default();
                        if submit(cx, send.clone(), e).is_err() {
                            cx.msg("Check the required fields, address and port.")
                        }
                    },
                    match d {
                        Dialog::Host(h) => rsx! {
                            div { class: "pair",
                                {field("name", "name", &h.name)}
                                label {
                                    "{cx.t(\"os\")}"
                                    select { name: "os", value: "{h.os}",
                                        for (k, v) in SYSTEMS.iter() {
                                            option { value: "{k}", selected: h.os == *k, "{v[0]}" }
                                        }
                                    }
                                }
                            }
                            div { class: "pair endpoint",
                                {field("address", "address", &h.address)}
                                label {
                                    "{cx.t(\"port\")}"
                                    input {
                                        name: "port",
                                        r#type: "number",
                                        min: "1",
                                        max: "65535",
                                        value: "{h.port}",
                                    }
                                }
                            }
                            div { class: "pair",
                                {field("username", "user", &h.user)}
                                label {
                                    "{cx.t(\"group\")}"
                                    input { name: "group", list: "group-list", value: "{h.group}" }
                                    datalist { id: "group-list",
                                        for g in &data.groups {
                                            option { value: "{g}" }
                                        }
                                    }
                                }
                            }
                            {credentials(h.credential_id.as_deref().unwrap_or(""), true)}
                            label {
                                "{cx.t(\"saved_password\")}"
                                input {
                                    r#type: "password",
                                    autocomplete: "new-password",
                                    name: "password",
                                    placeholder: "Leave empty to use the selected credential",
                                }
                            }
                            {field("notes", "notes", &h.notes)}
                        },
                        Dialog::Connect(_) | Dialog::Credential(_) => rsx! {
                            if let Dialog::Connect(Some(h)) = &*cx.dialog.read() {
                                p { dir: "ltr", "{h.summary(data.preferences.hide_ip)}" }
                            } else if login {
                                label {
                                    "SSH"
                                    input {
                                        name: "endpoint",
                                        autofocus: true,
                                        required: true,
                                        dir: "ltr",
                                        placeholder: "ssh root@example.org -p 22",
                                    }
                                }
                            } else {
                                {field("name", "name", existing.map(|c| c.name.as_str()).unwrap_or(""))}
                            }
                            label {
                                "{cx.t(\"credential\")}"
                                select {
                                    name: "kind",
                                    value: "{kind}",
                                    onchange: move |e| kind.set(e.value()),
                                    option { value: "PASSWORD", "{cx.t(\"password\")}" }
                                    option { value: "PRIVATE_KEY", "{cx.t(\"private_key\")}" }
                                    if login {
                                        option { value: "AGENT", "SSH agent" }
                                        if !data.credentials.is_empty() {
                                            option { value: "SAVED", "{cx.t(\"saved_credential\")}" }
                                        }
                                    }
                                }
                            }
                            if kind() == "SAVED" {
                                {credentials(&data.credentials[0].id, false)}
                            } else if kind() == "PRIVATE_KEY" {
                                label {
                                    "{cx.t(\"private_key\")}"
                                    textarea {
                                        name: "secret",
                                        rows: "5",
                                        dir: "ltr",
                                        spellcheck: "false",
                                        placeholder: "-----BEGIN OPENSSH PRIVATE KEY-----",
                                        value: "{secret_text}",
                                        oninput: move |e| secret_text.set(e.value()),
                                    }
                                }
                                div { class: "line",
                                    Button {
                                        variant: Outline,
                                        onclick: move |_| {
                                            spawn(async move {
                                                if let Some(file) =
                                                    rfd::AsyncFileDialog::new().pick_file().await
                                                {
                                                    let path = file.path().to_owned();
                                                    let name = path
                                                        .file_name()
                                                        .map(|n| n.to_string_lossy().into_owned())
                                                        .unwrap_or_default();
                                                    match std::fs::read(&path) {
                                                        Ok(bytes)
                                                            if bytes.len() <= 65536
                                                                && String::from_utf8(bytes.clone())
                                                                    .is_ok_and(|t| {
                                                                        t.contains("PRIVATE KEY-----")
                                                                    }) =>
                                                        {
                                                            secret_text.set(
                                                                String::from_utf8(bytes)
                                                                    .unwrap_or_default(),
                                                            );
                                                            key_file.set(name);
                                                        }
                                                        _ => cx.msg("operation_failed"),
                                                    }
                                                }
                                            });
                                        },
                                        Icon { name: "folder-open" }
                                        "{cx.t(\"choose_key_file\")}"
                                    }
                                    if !key_file.read().is_empty() {
                                        code { dir: "ltr", "{key_file}" }
                                    }
                                }
                                label {
                                    "{cx.t(\"passphrase\")}"
                                    input {
                                        r#type: "password",
                                        autocomplete: "new-password",
                                        name: "passphrase",
                                    }
                                }
                            } else if kind() == "PASSWORD" {
                                label {
                                    "{cx.t(\"password\")}"
                                    div { class: "line",
                                        input {
                                            r#type: if show() { "text" } else { "password" },
                                            autocomplete: "new-password",
                                            name: "secret",
                                        }
                                        Action {
                                            icon: if show() { "eye-off" } else { "eye" },
                                            title: cx.t("show_password"),
                                            onclick: move |_| show.toggle(),
                                        }
                                    }
                                }
                            }
                            if existing.is_some() {
                                p { "Leave the secret blank to keep it." }
                            }
                        },
                        Dialog::Group | Dialog::Key => rsx! {
                            {field("name", "name", "")}
                        },
                        Dialog::Snippet(s) => rsx! {
                            {field("name", "name", &s.name)}
                            label {
                                "{cx.t(\"snippet_command\")}"
                                textarea {
                                    name: "command",
                                    dir: "ltr",
                                    rows: "6",
                                    spellcheck: "false",
                                    value: "{s.command}",
                                }
                            }
                        },
                        Dialog::Public(s) => rsx! {
                            textarea { readonly: true, rows: "6", value: "{s}" }
                            Button {
                                variant: Outline,
                                onclick: move |_| {
                                    if let Dialog::Public(text) = &*cx.dialog.peek() {
                                        clipboard(cx, text, "public_key_copied")
                                    }
                                },
                                "{cx.t(\"copy_public_key\")}"
                            }
                        },
                        Dialog::Backup(restore) => rsx! {
                            p {
                                if restore {
                                    "{cx.t(\"restore_detail\")}"
                                } else {
                                    "{cx.t(\"backup_detail\")}"
                                }
                            }
                            label {
                                "{cx.t(\"backup_password\")}"
                                input {
                                    name: "pass",
                                    r#type: "password",
                                    autocomplete: "new-password",
                                    required: true,
                                }
                            }
                            if !restore {
                                label {
                                    "{cx.t(\"repeat_password\")}"
                                    input {
                                        name: "confirm",
                                        r#type: "password",
                                        autocomplete: "new-password",
                                        required: true,
                                    }
                                }
                            }
                        },
                        Dialog::Vault(enable) => rsx! {
                            if enable {
                                // Entry screen like the unlock gate: new
                                // passphrase plus its repeat, validated on submit.
                                div { class: "tile",
                                    Icon { name: "lock-keyhole" }
                                }
                                p { "{cx.t(\"vault_password_detail\")}" }
                                label {
                                    "{cx.t(\"passphrase\")}"
                                    input {
                                        autofocus: true,
                                        r#type: "password",
                                        autocomplete: "new-password",
                                        name: "pass",
                                        required: true,
                                        placeholder: "12 or more characters",
                                    }
                                }
                                label {
                                    "{cx.t(\"repeat_password\")}"
                                    input {
                                        r#type: "password",
                                        autocomplete: "new-password",
                                        name: "confirm",
                                        required: true,
                                        placeholder: "{cx.t(\"repeat_password\")}",
                                    }
                                }
                            } else {
                                p { "{cx.t(\"vault_password_off_detail\")}" }
                                label {
                                    "{cx.t(\"current_passphrase\")}"
                                    input {
                                        autofocus: true,
                                        r#type: "password",
                                        autocomplete: "current-password",
                                        name: "pass",
                                        required: true,
                                        placeholder: "{cx.t(\"passphrase\")}",
                                    }
                                }
                            }
                        },
                        Dialog::Confirm(k, _) => rsx! {
                            p {
                                {
                                    cx.t(
                                        match k {
                                            "pin" => "forget_warning",
                                            "close" => "close_session",
                                            "lock" | "all" => "disconnect_all",
                                            _ => "delete_warning",
                                        },
                                    )
                                }
                            }
                        },
                        Dialog::Run(s) => rsx! {
                            pre { dir: "ltr", "{s.command}" }
                            select { name: "target",
                                for tab in cx.tabs.read().iter().filter(|t| t.status == "connected") {
                                    option { value: "{tab.key}", selected: *cx.current.read() == tab.key,
                                        "{tab.login.host.label(data.preferences.hide_ip)}"
                                    }
                                }
                            }
                            select { name: "action",
                                option { value: "insert", "{cx.t(\"insert\")}" }
                                option { value: "run", "{cx.t(\"run_snippet\")}" }
                            }
                        },
                        _ => rsx! {},
                    }
                    div { class: "buttons",
                        Button {
                            variant: Outline,
                            onclick: move |_| cx.show(Dialog::None),
                            "{cx.t(\"cancel\")}"
                        }
                        Button {
                            variant: if destructive { Destructive } else { ButtonVariant::Default },
                            button_type: "submit",
                            "{cx.t(action)}"
                        }
                    }
                }
            }
        }
    }
}
