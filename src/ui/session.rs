use super::panels;
use super::*;
use serde_json::{Value, json};
type Bridge = Signal<Option<document::Eval>>;
fn tell(bridge: Bridge, msg: Value) {
    if let Some(ev) = *bridge.peek() {
        let _ = ev.send(msg);
    }
}
fn theme(p: &Preferences) -> Value {
    let t = &THEMES[&p.palette];
    json!({"background":t[1],"foreground":t[2],"cursor":t[3],"selectionBackground":format!("{}66",t[3])})
}
#[derive(Copy, Clone)]
struct View {
    bridge: Bridge,
    status: Signal<&'static str>,
    pin: Signal<Option<Pin>>,
    attempt: Signal<u32>,
    editor: Signal<Option<String>>,
    history: Signal<Vec<String>>,
    tunnels: Signal<Vec<tunnel::Tunnel>>,
    panel: Signal<&'static str>,
}
fn send(cx: Cx, key: &str, data: Vec<u8>) {
    if data.is_empty() {
        return;
    }
    if let Some(tx) = cx
        .tabs
        .peek()
        .iter()
        .find(|t| t.key == key && t.status == "connected")
        .and_then(|t| t.tx.as_ref())
        && tx.try_send(Input::Data(Zeroizing::new(data))).is_err()
    {
        cx.msg("Input queue full. Please retry.");
    }
}
fn mount(mut cx: Cx, mut view: View, key: String, login: Login) {
    let prefs = cx.vault.peek().preferences.clone();
    let mut ev = document::eval(include_str!("../../assets/terminal.js"));
    let init = json!({"id":format!("pty-{key}"),"size":prefs.font_size,"autocomplete":prefs.autocomplete,"theme":theme(&prefs)});
    if ev.send(init).is_err() {
        cx.msg("operation_failed");
        return;
    }
    view.bridge.set(Some(ev));
    let (shell, rx) = ssh::shell(login.clone(), prefs.clone());
    let (ack, acks) = async_channel::bounded::<()>(8);
    let uid = key.clone();
    spawn(async move {
        while let Ok(m) = ev.recv::<Value>().await {
            let text = m["data"].as_str().unwrap_or("");
            match m["type"].as_str() {
                Some("ack") => {
                    let _ = ack.try_send(());
                }
                Some("input") => send(cx, &uid, text.as_bytes().to_vec()),
                Some("binary") => {
                    if let Ok(b) = STANDARD.decode(text) {
                        send(cx, &uid, b)
                    }
                }
                Some("copied") => cx.msg(if text == "1" {
                    "output_copied"
                } else {
                    "copy_failed"
                }),
                Some("paste") => {
                    if text.len() > 32768 {
                        cx.msg("input_too_long")
                    } else {
                        view.editor.set(Some(text.into()))
                    }
                }
                Some("zoom") => {
                    let d = m["delta"].as_i64().unwrap_or(0).clamp(-1, 1);
                    cx.commit(|v| {
                        v.preferences.font_size =
                            (v.preferences.font_size as i64 + d).clamp(10, 22) as u8
                    });
                }
                Some("resize") => {
                    let size = |k: &str| m[k].as_u64().unwrap_or(24).clamp(2, 2000) as u32;
                    if let Some(tx) = cx
                        .tabs
                        .peek()
                        .iter()
                        .find(|t| t.key == uid)
                        .and_then(|t| t.tx.as_ref())
                    {
                        let _ = tx.try_send(Input::Resize(size("cols"), size("rows")));
                    }
                }
                _ => {}
            }
        }
    });
    spawn(async move {
        let mut in_flight = 0;
        while let Ok(event) = rx.recv().await {
            let status = match event {
                Update::Output(bytes) => {
                    // Bound outstanding renderer writes even during a burst of stdout.
                    if in_flight >= 8 {
                        if acks.recv().await.is_err() {
                            break;
                        }
                        in_flight -= 1;
                    }
                    if ev
                        .send(json!({"type":"bytes","data":STANDARD.encode(bytes)}))
                        .is_err()
                    {
                        break;
                    }
                    in_flight += 1;
                    continue;
                }
                Update::Connected => {
                    cx.commit(|v| v.record(&login.host, "connected_event"));
                    if prefs.autocomplete {
                        let l = login.clone();
                        spawn(async move {
                            if let Ok(history) =
                                worker(move || Ok(files::history(&l.auxiliary()?.sftp()?))).await
                            {
                                tell(view.bridge, json!({"type":"history","items":history}));
                                view.history.set(history);
                            }
                        });
                    }
                    "connected"
                }
                Update::Reconnecting(n) => {
                    view.attempt.set(n);
                    "reconnecting"
                }
                Update::Error(Fault::Trust(p)) => {
                    view.pin.set(Some(p));
                    "trust_required"
                }
                Update::Error(f) => f.text(),
                Update::Exited => {
                    cx.close(&key);
                    break;
                }
            };
            if status != "connected" {
                view.tunnels.write().clear();
                view.history.write().clear();
                view.editor.set(None);
                view.panel.set("terminal");
                let _ = ev.send(json!({"type":"offline"}));
            }
            view.status.set(status);
            if let Some(t) = cx.tabs.write().iter_mut().find(|t| t.key == key) {
                t.status = status;
                t.tx = if status == "connected" {
                    Some(shell.tx.clone())
                } else {
                    None
                };
            }
            if status == "connected" {
                let _ = ev.send(json!({"type":"connected"}));
            }
        }
        drop(shell);
    });
}
#[component]
pub(super) fn SessionView(uid: String, visible: bool) -> Element {
    let mut cx = use_cx();
    let login = use_hook(|| {
        cx.tabs
            .peek()
            .iter()
            .find(|t| t.key == uid)
            .unwrap()
            .login
            .clone()
    });
    let mut view = View {
        bridge: use_signal(|| None),
        status: use_signal(|| "connecting"),
        pin: use_signal(|| None),
        attempt: use_signal(|| 0),
        editor: use_signal(|| None),
        history: use_signal(Vec::new),
        tunnels: use_signal(Vec::new),
        panel: use_signal(|| "terminal"),
    };
    let mut reading = use_signal(|| false);
    let mut find = use_signal(String::new);
    let mut keys = use_signal(|| false);
    let mut masked = use_signal(|| false);
    let mut snippet = use_signal(|| false);
    let mut query = use_signal(String::new);
    let mut modifier = use_signal(|| "");
    use_drop(move || tell(view.bridge, json!({"type":"close"})));
    use_effect(move || {
        let p = &cx.vault.read().preferences;
        tell(
            view.bridge,
            json!({"type":"theme","autocomplete":p.autocomplete,"size":p.font_size,"theme":theme(p)}),
        );
    });
    let focus_key = uid.clone();
    use_effect(move || {
        if *cx.current.read() == focus_key
            && *cx.page.read() == "sessions"
            && *view.panel.read() == "terminal"
        {
            tell(view.bridge, json!({"type":"focus"}));
        }
    });
    let status = (view.status)();
    let connected = status == "connected";
    let panel = (view.panel)();
    let prefs = cx.vault.read().preferences.clone();
    let bg = &THEMES[&prefs.palette][1];
    let hide = prefs.hide_ip;
    let class = if visible { "session" } else { "session gone" };
    let style = if panel == "terminal" {
        "display:flex"
    } else {
        "display:none"
    };
    let key = uid.clone();
    let l = login.clone();
    let reject = uid.clone();
    let retry = uid.clone();
    let another = login.clone();
    let resume = move |p: Option<Pin>| {
        if let Some(p) = p {
            if cx
                .vault
                .peek()
                .pins
                .iter()
                .any(|a| a.endpoint == p.endpoint && a.key != p.key)
            {
                cx.msg("host_changed");
                return;
            }
            if !cx.commit(|v| {
                if !v.pins.iter().any(|a| a.endpoint == p.endpoint) {
                    v.pins.push(p)
                }
            }) {
                return;
            }
        }
        cx.close(&retry);
        cx.start(another.clone());
    };
    let mut review = move |text: String| {
        if text.len() > 32768 {
            cx.msg("input_too_long");
            return;
        }
        view.editor.set(Some(text.replace("\r\n", "\n")));
    };
    let toggle_read = move |_| {
        reading.toggle();
        tell(view.bridge, json!({"type":"read","value":reading()}));
    };
    let action = move |name: &'static str| move |_| tell(view.bridge, json!({"type":name}));
    let editor_key = uid.clone();
    rsx! {
        section { class,
            div { class: "tabbar",
                div { class: "tabs",
                    for t in cx.tabs.read().iter() {
                        {
                            let a = t.key.clone();
                            let b = a.clone();
                            let label = t.login.host.label(hide);
                            let color = if t.status == "connected" { "green" } else { "amber" };
                            rsx! {
                                div { class: if t.key == uid { "tab selected" } else { "tab" },
                                    button { onclick: move |_| cx.open(a.clone()),
                                        i { class: "dot {color}" }
                                        "{label}"
                                    }
                                    Action {
                                        icon: "x",
                                        title: cx.t("disconnect"),
                                        onclick: move |_| cx.show(Dialog::Confirm("close", b.clone())),
                                    }
                                }
                            }
                        }
                    }
                }
                Action {
                    icon: "plus",
                    title: cx.t("quick_connect"),
                    onclick: move |_| cx.show(Dialog::Connect(None)),
                }
                Action {
                    icon: "unplug",
                    title: cx.t("disconnect_all"),
                    onclick: move |_| cx.show(Dialog::Confirm("all", String::new())),
                }
                Action {
                    icon: if (cx.full)() { "minimize" } else { "maximize" },
                    title: cx.t("fullscreen"),
                    onclick: move |_| cx.full.toggle(),
                }
            }
            div { class: "session-tools",
                for (p, i) in [
                    ("terminal", "terminal"),
                    ("files", "folder-open"),
                    ("metrics", "activity"),
                    ("tunnels", "git-fork"),
                ]
                {
                    Button {
                        variant: Ghost,
                        disabled: !connected && p != "terminal",
                        class: if panel == p { "active" } else { "" },
                        onclick: move |_| view.panel.set(p),
                        Icon { name: i }
                        "{cx.t(p)}"
                    }
                }
                div { class: "push" }
                code { dir: "ltr", "{login.host.summary(hide)}" }
            }
            div { class: "terminal", style: "{style};background:{bg}",
                div {
                    class: "pty",
                    dir: "ltr",
                    id: "pty-{uid}",
                    onmounted: move |_| mount(cx, view, key.clone(), l.clone()),
                }
                if !connected {
                    div { class: "session-cover",
                        if let Some(pin) = (view.pin)() {
                            div { class: "verify",
                                span { class: "tile",
                                    Icon { name: "fingerprint" }
                                }
                                h2 { "{cx.t(\"trust_title\")}" }
                                p { "{cx.t(\"trust_detail\")}" }
                                b { dir: "ltr", "{pin.endpoint}" }
                                pre { dir: "ltr", "{pin.fingerprint}" }
                                div { class: "buttons",
                                    Button {
                                        variant: Outline,
                                        onclick: move |_| cx.close(&reject),
                                        "{cx.t(\"reject\")}"
                                    }
                                    Button { onclick: move |_| resume(Some(pin.clone())),
                                        "{cx.t(\"trust\")}"
                                    }
                                }
                            }
                        } else {
                            div { class: "verify",
                                h2 { "{cx.t(status)}" }
                                if status == "reconnecting" {
                                    p { "{(view.attempt)()} / 5" }
                                }
                                if matches!(status, "connecting" | "reconnecting") {
                                    span { class: "spin" }
                                } else if status != "host_changed" {
                                    Button { onclick: move |_| resume(None), "{cx.t(\"retry\")}" }
                                }
                            }
                        }
                    }
                }
            }
            if panel == "terminal" && connected {
                if reading() {
                    div { class: "bar",
                        input {
                            autofocus: true,
                            value: "{find}",
                            placeholder: cx.t("find_output"),
                            oninput: move |e| {
                                find.set(e.value());
                                tell(view.bridge, json!({ "type" : "find", "data" : e.value() }));
                            },
                        }
                        Action {
                            icon: "search",
                            title: cx.t("find_output"),
                            onclick: move |_| tell(view.bridge, json!({ "type" : "find", "data" : find() })),
                        }
                        Button { variant: Outline, onclick: action("all"), "{cx.t(\"select_all\")}" }
                        Action {
                            icon: "copy",
                            title: cx.t("copy"),
                            onclick: action("copy"),
                        }
                        Action {
                            icon: "arrow-up",
                            title: cx.t("scroll_top"),
                            onclick: action("top"),
                        }
                        Action {
                            icon: "arrow-down",
                            title: cx.t("follow"),
                            onclick: action("bottom"),
                        }
                    }
                }
                if keys() {
                    div { class: "bar extras",
                        for k in ["Ctrl", "Alt", "Shift"] {
                            Button {
                                variant: Outline,
                                class: if modifier() == k { "active" } else { "" },
                                onclick: move |_| modifier.set(if modifier() == k { "" } else { k }),
                                "{k}"
                            }
                        }
                        for (name, code) in special_keys() {
                            {
                                let k = uid.clone();
                                rsx! {
                                    Button {
                                        variant: Outline,
                                        onclick: move |_| {
                                            let bytes = modified(&code, modifier());
                                            modifier.set("");
                                            send(cx, &k, bytes);
                                        },
                                        "{name}"
                                    }
                                }
                            }
                        }
                    }
                }
                if snippet() {
                    div { class: "snippetbar",
                        input {
                            placeholder: cx.t("search_snippets"),
                            value: "{query}",
                            oninput: move |e| query.set(e.value()),
                        }
                        for s in cx.vault
                            .read()
                            .snippets
                            .iter()
                            .filter(|s| s.name.to_lowercase().contains(&query().to_lowercase()))
                        {
                            {
                                let cmd = s.command.clone();
                                rsx! {
                                    Button {
                                        variant: Outline,
                                        onclick: move |_| {
                                            snippet.set(false);
                                            review(cmd.clone());
                                        },
                                        "{s.name}"
                                    }
                                }
                            }
                        }
                    }
                }
                if let Some(text) = (view.editor)() {
                    div { class: "editor",
                        if !masked() && prefs.autocomplete && text.len() >= 2 {
                            div { class: "suggestions",
                                for cmd in view.history.read().iter().filter(|c| c.starts_with(&text) && **c != text).take(3) {
                                    {
                                        let c = cmd.clone();
                                        rsx! {
                                            button { onclick: move |_| view.editor.set(Some(c.clone())), "{cmd}" }
                                        }
                                    }
                                }
                            }
                        }
                        if masked() {
                            input {
                                r#type: "password",
                                autocomplete: "new-password",
                                value: "{text}",
                                oninput: move |e| view.editor.set(Some(e.value())),
                            }
                        } else {
                            textarea {
                                autofocus: true,
                                dir: "ltr",
                                spellcheck: "false",
                                rows: "3",
                                value: "{text}",
                                oninput: move |e| view.editor.set(Some(e.value())),
                            }
                        }
                        div { class: "line",
                            Action {
                                icon: if masked() { "eye-off" } else { "eye" },
                                title: cx.t("secret_input"),
                                onclick: move |_| masked.toggle(),
                            }
                            small {
                                if text.contains(['\n', '\r']) {
                                    "Multiple lines can execute on insert."
                                } else {
                                    "{cx.t(\"review_input\")}"
                                }
                            }
                            div { class: "push" }
                            for (k, run) in [("insert", false), ("send", true)] {
                                {
                                    let key = editor_key.clone();
                                    rsx! {
                                        Button {
                                            variant: if run { ButtonVariant::Default } else { Outline },
                                            onclick: move |_| {
                                                let mut value = (view.editor)().unwrap_or_default();
                                                if value.len() > 32768 {
                                                    cx.msg("input_too_long");
                                                    return;
                                                }
                                                if run {
                                                    value.push('\r')
                                                }
                                                send(cx, &key, value.into_bytes());
                                                view.editor.set(None);
                                                masked.set(false);
                                                tell(view.bridge, json!({ "type" : "focus" }));
                                            },
                                            "{cx.t(k)}"
                                        }
                                    }
                                }
                            }
                            Action {
                                icon: "x",
                                title: cx.t("close"),
                                onclick: move |_| {
                                    view.editor.set(None);
                                    masked.set(false);
                                },
                            }
                        }
                    }
                }
                div { class: "bar",
                    Action {
                        icon: "book-open",
                        title: cx.t("read_mode"),
                        active: reading(),
                        onclick: toggle_read,
                    }
                    Action {
                        icon: "keyboard",
                        title: cx.t("extra_keyboard"),
                        active: keys(),
                        onclick: move |_| keys.toggle(),
                    }
                    Action {
                        icon: "trash-2",
                        title: cx.t("clear"),
                        onclick: action("clear"),
                    }
                    Button { variant: Ghost, onclick: move |_| snippet.toggle(),
                        Icon { name: "braces" }
                        "{cx.t(\"snippets\")}"
                    }
                    Button {
                        variant: Outline,
                        class: if view.editor.read().is_some() { "active" } else { "" },
                        onclick: move |_| {
                            if view.editor.peek().is_some() {
                                view.editor.set(None);
                                masked.set(false);
                            } else {
                                review(String::new())
                            }
                        },
                        Icon { name: "pencil" }
                        "{cx.t(\"command\")}"
                    }
                    div { class: "push" }
                    span { class: "green",
                        i { class: "dot" }
                        "{cx.t(status)}"
                    }
                }
            }
            if connected {
                panels::Panels {
                    uid: uid.clone(),
                    panel: panel.to_string(),
                    tunnels: view.tunnels,
                }
            }
        }
    }
}
fn special_keys() -> Vec<(String, String)> {
    let mut keys = vec![];
    for (n, v) in [
        ("Esc", "\x1b"),
        ("Tab", "\t"),
        ("↑", "\x1b[A"),
        ("↓", "\x1b[B"),
        ("←", "\x1b[D"),
        ("→", "\x1b[C"),
        ("Home", "\x1b[H"),
        ("End", "\x1b[F"),
        ("PgUp", "\x1b[5~"),
        ("PgDn", "\x1b[6~"),
        ("Del", "\x1b[3~"),
        ("Enter", "\r"),
    ] {
        keys.push((n.to_string(), v.to_string()));
    }
    for (i, c) in [
        "OP", "OQ", "OR", "OS", "[15~", "[17~", "[18~", "[19~", "[20~", "[21~", "[23~", "[24~",
    ]
    .iter()
    .enumerate()
    {
        keys.push((format!("F{}", i + 1), format!("\x1b{c}")));
    }
    for c in "abcdefghijklmnopqrstuvwxyz/|~_-:;!@$%&*()[]{}<>\\'\"".chars() {
        keys.push((c.to_string(), c.to_string()));
    }
    keys
}
fn modified(s: &str, m: &str) -> Vec<u8> {
    match m {
        "Ctrl" if s.len() == 1 => vec![s.as_bytes()[0] & 31],
        "Alt" => format!("\x1b{s}").into_bytes(),
        "Shift" => s.to_uppercase().into_bytes(),
        _ => s.as_bytes().to_vec(),
    }
}
