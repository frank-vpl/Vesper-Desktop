use super::*;
#[component]
pub(super) fn Toolkit() -> Element {
    let cx = use_cx();
    let p = (cx.page)();
    let mut search = use_signal(String::new);
    let v = cx.vault.read();
    let q = search().to_lowercase();
    let total = match p {
        "credentials" => v.credentials.len(),
        "snippets" => v.snippets.len(),
        "activity" => v.events.len(),
        _ => v.pins.len(),
    };
    rsx! {
        section { class: "content",
            div { class: "heading",
                h1 { "{cx.t(p)}" }
                Badge { "{total}" }
                div { class: "push" }
                if p == "credentials" {
                    Button {
                        variant: Outline,
                        onclick: move |_| cx.show(Dialog::Key),
                        Icon { name: "key-round" }
                        "{cx.t(\"generate_key\")}"
                    }
                    Button { onclick: move |_| cx.show(Dialog::Credential(String::new())),
                        Icon { name: "plus" }
                        "{cx.t(\"new_credential\")}"
                    }
                } else if p == "snippets" {
                    Button { onclick: move |_| cx.show(Dialog::Snippet(Snippet::default())),
                        Icon { name: "plus" }
                        "{cx.t(\"new_snippet\")}"
                    }
                } else if p == "activity" && total > 0 {
                    Button {
                        variant: Outline,
                        onclick: move |_| cx.show(Dialog::Confirm("activity", String::new())),
                        "{cx.t(\"clear\")}"
                    }
                }
            }
            if p == "snippets" {
                div { class: "search",
                    Icon { name: "search" }
                    input {
                        placeholder: cx.t("search_snippets"),
                        value: "{search}",
                        oninput: move |e| search.set(e.value()),
                    }
                }
            }
            if total == 0 {
                Empty { icon: "inbox", title: cx.t("no_items") }
            }
            div { class: "collection",
                if p == "credentials" {
                    for c in &v.credentials {
                        {
                            let k = c.id.clone();
                            let key = k.clone();
                            let pk = c.public_key.clone();
                            let label = cx.t(if c.kind == "PASSWORD" { "password" } else { "private_key" });
                            rsx! {
                                div { class: "entry",
                                    span { class: "tile",
                                        Icon { name: "key-round" }
                                    }
                                    div { class: "details",
                                        h3 { "{c.name}" }
                                        small { "{label}" }
                                    }
                                    div { class: "push" }
                                    if !pk.is_empty() {
                                        Action {
                                            title: cx.t("copy_public_key"),
                                            icon: "copy",
                                            onclick: move |_| {
                                                clipboard(&pk);
                                                cx.msg("public_key_copied")
                                            },
                                        }
                                    }
                                    Action {
                                        title: cx.t("edit"),
                                        icon: "pencil",
                                        onclick: move |_| cx.show(Dialog::Credential(k.clone())),
                                    }
                                    Action {
                                        title: cx.t("delete"),
                                        icon: "trash-2",
                                        onclick: move |_| cx.show(Dialog::Confirm("credential", key.clone())),
                                    }
                                }
                            }
                        }
                    }
                } else if p == "snippets" {
                    for s in v.snippets
                        .iter()
                        .filter(|s| {
                            s.name.to_lowercase().contains(&q) || s.command.to_lowercase().contains(&q)
                        })
                    {
                        {
                            let a = s.clone();
                            let b = s.clone();
                            let k = s.id.clone();
                            let cmd = s.command.clone();
                            rsx! {
                                div { class: "entry",
                                    span { class: "tile",
                                        Icon { name: "terminal" }
                                    }
                                    div { class: "details",
                                        h3 { "{s.name}" }
                                        code { dir: "ltr", "{s.command}" }
                                    }
                                    div { class: "push" }
                                    Action {
                                        icon: "copy",
                                        title: cx.t("copy"),
                                        onclick: move |_| clipboard(&cmd),
                                    }
                                    Action {
                                        icon: "pencil",
                                        title: cx.t("edit"),
                                        onclick: move |_| cx.show(Dialog::Snippet(a.clone())),
                                    }
                                    Action {
                                        icon: "trash-2",
                                        title: cx.t("delete"),
                                        onclick: move |_| cx.show(Dialog::Confirm("snippet", k.clone())),
                                    }
                                    Button {
                                        variant: Outline,
                                        onclick: move |_| {
                                            if cx.tabs.peek().iter().any(|t| t.status == "connected") {
                                                cx.show(Dialog::Run(b.clone()))
                                            } else {
                                                cx.msg("no_sessions")
                                            }
                                        },
                                        Icon { name: "play" }
                                        "{cx.t(\"insert\")}"
                                    }
                                }
                            }
                        }
                    }
                } else if p == "known_hosts" {
                    for pin in &v.pins {
                        {
                            let ep = pin.endpoint.clone();
                            let label = if v.preferences.hide_ip {
                                v.hosts
                                    .iter()
                                    .find(|h| h.endpoint() == ep)
                                    .map(|h| h.label(true))
                                    .unwrap_or_else(|| domain::mask(
                                        ep.rsplit_once(':').map(|x| x.0).unwrap_or(""),
                                    ))
                            } else {
                                ep.clone()
                            };
                            rsx! {
                                div { class: "entry",
                                    Icon { name: "fingerprint" }
                                    div { class: "details",
                                        h3 { "{label}" }
                                        code { dir: "ltr", "{pin.fingerprint}" }
                                    }
                                    div { class: "push" }
                                    Button {
                                        variant: Outline,
                                        onclick: move |_| cx.show(Dialog::Confirm("pin", ep.clone())),
                                        "{cx.t(\"forget\")}"
                                    }
                                }
                            }
                        }
                    }
                } else {
                    for event in v.events.iter().rev() {
                        {
                            let label = v
                                .hosts
                                .iter()
                                .find(|h| h.id == event.host)
                                .map(|h| h.label(v.preferences.hide_ip))
                                .unwrap_or_else(|| cx.t("quick_connect"));
                            rsx! {
                                div { class: "entry",
                                    Icon { name: "activity" }
                                    h3 { "{label}" }
                                    Badge { "{cx.t(&event.kind)}" }
                                    div { class: "push" }
                                    small { "{age(event.time)}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
#[component]
pub(super) fn Settings() -> Element {
    let cx = use_cx();
    let p = cx.vault.read().preferences.clone();
    let theme = &THEMES[&p.palette];
    let bg = &theme[1];
    let fg = &theme[2];
    let toggle = |k: &'static str, checked: bool, change: fn(&mut Preferences)| {
        rsx! {
            button {
                class: "setting",
                role: "switch",
                "aria-checked": checked,
                onclick: move |_| {
                    cx.commit(|v| change(&mut v.preferences));
                },
                "{cx.t(k)}"
                span { class: if checked { "toggle on" } else { "toggle" },
                    i {}
                }
            }
        }
    };
    rsx! {
        section { class: "content",
            div { class: "heading",
                h1 { "{cx.t(\"settings\")}" }
            }
            div { class: "preferences",
                section {
                    h3 {
                        Icon { name: "sliders-horizontal" }
                        "{cx.t(\"appearance\")}"
                    }
                    div { class: "setting",
                        "{cx.t(\"appearance\")}"
                        select {
                            value: "{p.appearance}",
                            onchange: move |e| {
                                cx.commit(|v| v.preferences.appearance = e.value());
                            },
                            for k in ["DARK", "LIGHT", "SYSTEM"] {
                                option { value: k, selected: p.appearance == k,
                                    "{cx.t(&k.to_lowercase())}"
                                }
                            }
                        }
                    }
                    div { class: "setting",
                        "{cx.t(\"language\")}"
                        select {
                            value: "{p.language}",
                            onchange: move |e| {
                                cx.commit(|v| v.preferences.language = e.value());
                            },
                            for (k, label) in [
                                ("en", "English"),
                                ("fa", "فارسی"),
                                ("ar", "العربية"),
                                ("de", "Deutsch"),
                                ("fr", "Français"),
                                ("tr", "Türkçe"),
                                ("ru", "Русский"),
                                ("zh", "简体中文"),
                            ]
                            {
                                option { value: k, selected: p.language == k, "{label}" }
                            }
                        }
                    }
                    {toggle("hide_ip", p.hide_ip, |p| p.hide_ip = !p.hide_ip)}
                    if cfg!(any(windows, target_os = "macos")) {
                        {toggle("secure_screen", p.secure_screen, |p| p.secure_screen = !p.secure_screen)}
                    }
                }
                section {
                    h3 {
                        Icon { name: "terminal" }
                        "{cx.t(\"terminal\")}"
                    }
                    div { class: "setting",
                        "{cx.t(\"terminal_theme\")}"
                        select {
                            value: "{p.palette}",
                            onchange: move |e| {
                                cx.commit(|v| v.preferences.palette = e.value());
                            },
                            for (k, t) in THEMES.iter() {
                                option { value: k, selected: p.palette == *k, "{t[0]}" }
                            }
                        }
                    }
                    div { class: "setting",
                        "{cx.t(\"font_size\")}"
                        select {
                            value: "{p.font_size}",
                            onchange: move |e| {
                                cx.commit(|v| v.preferences.font_size = e.value().parse().unwrap_or(14));
                            },
                            for n in 10..=22 {
                                option { value: "{n}", selected: n == p.font_size, "{n} px" }
                            }
                        }
                    }
                    pre {
                        style: "background:{bg};color:{fg};font-size:{p.font_size}px",
                        dir: "ltr",
                        "user@vesper:~$ uptime\n 12:04 up 2 days, 1 user"
                    }
                    {toggle("autocomplete", p.autocomplete, |p| p.autocomplete = !p.autocomplete)}
                }
                section {
                    h3 {
                        Icon { name: "network" }
                        "{cx.t(\"network\")}"
                    }
                    {toggle("auto_reconnect", p.reconnect, |p| p.reconnect = !p.reconnect)}
                    {toggle("keep_alive", p.keep_alive, |p| p.keep_alive = !p.keep_alive)}
                    {toggle("low_power", p.low_power, |p| p.low_power = !p.low_power)}
                    p { "{cx.t(\"terminal_detail\")}" }
                    small { "Connection settings apply to new sessions." }
                }
                section {
                    h3 {
                        Icon { name: "shield-check" }
                        "{cx.t(\"security\")}"
                    }
                    button {
                        class: "setting",
                        role: "switch",
                        "aria-checked": p.vault_password,
                        onclick: move |_| cx.show(Dialog::Vault(!p.vault_password)),
                        "{cx.t(\"vault_password\")}"
                        span { class: if p.vault_password { "toggle on" } else { "toggle" },
                            i {}
                        }
                    }
                    p { "{cx.t(\"vault_password_detail\")}" }
                    p { "{cx.t(\"backup_detail\")}" }
                    for (r, ico, label) in [(false, "upload", "backup"), (true, "download", "restore")] {
                        Button {
                            class: "wide",
                            variant: Outline,
                            onclick: move |_| cx.show(Dialog::Backup(r)),
                            Icon { name: ico }
                            "{cx.t(label)}"
                        }
                    }
                    small { "{cx.t(\"local_only\")}" }
                }
            }
        }
    }
}
