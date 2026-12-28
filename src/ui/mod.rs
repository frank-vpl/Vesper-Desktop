use base64::{Engine, engine::general_purpose::STANDARD};
use dioxus::prelude::*;
use std::{
    collections::HashMap,
    sync::{Arc, LazyLock, Mutex},
};
use vesper_desktop::{
    domain::{self, Credential, Host, Pin, Preferences, SYSTEMS, Snippet, THEMES, Vault, id},
    files,
    ssh::{self, Fault, Input, Login, Update},
    storage::{self, Store},
    tunnel,
};
use zeroize::Zeroizing;
mod components;
mod dialogs;
mod fleet;
mod panels;
mod session;
mod tools;
use components::{ButtonVariant::*, *};
static TEXT: LazyLock<HashMap<String, HashMap<String, String>>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../../assets/i18n.json")).unwrap());
fn translate(lang: &str, k: &str) -> String {
    TEXT.get(lang)
        .and_then(|d| d.get(k))
        .or_else(|| TEXT["en"].get(k))
        .cloned()
        .unwrap_or_else(|| k.replace('_', " "))
}
async fn worker<T: Send + 'static>(
    work: impl FnOnce() -> anyhow::Result<T> + Send + 'static,
) -> anyhow::Result<T> {
    let (tx, rx) = async_channel::bounded(1);
    std::thread::spawn(move || {
        let _ = tx.send_blocking(work());
    });
    rx.recv().await?
}
#[derive(Clone, PartialEq)]
enum Dialog {
    None,
    Host(Host),
    Connect(Option<Host>),
    Group,
    Credential(String),
    Snippet(Snippet),
    Key,
    Confirm(&'static str, String),
    Backup(bool),
    Vault(bool),
    Public(String),
    Run(Snippet),
}
#[derive(Clone)]
struct Tab {
    key: String,
    login: Login,
    status: &'static str,
    tx: Option<std::sync::mpsc::SyncSender<Input>>,
}
#[derive(Clone, Copy)]
struct Cx {
    store: Signal<Option<Arc<Mutex<Store>>>>,
    vault: Signal<Vault>,
    page: Signal<&'static str>,
    group: Signal<String>,
    dialog: Signal<Dialog>,
    notice: Signal<String>,
    tabs: Signal<Vec<Tab>>,
    current: Signal<String>,
    busy: Signal<bool>,
    full: Signal<bool>,
}
impl Cx {
    fn t(self, k: &str) -> String {
        translate(&self.vault.read().preferences.language, k)
    }
    fn go(mut self, page: &'static str) {
        self.page.set(page);
        self.group.set(String::new());
        self.full.set(false);
    }
    fn show(mut self, d: Dialog) {
        self.notice.set(String::new());
        self.dialog.set(d);
    }
    fn msg(mut self, k: &str) {
        // Toast: show, then auto-dismiss unless a newer toast replaced it.
        let text = self.t(k);
        self.notice.set(text.clone());
        spawn(async move {
            let _ = worker(move || {
                std::thread::sleep(std::time::Duration::from_millis(3500));
                Ok(())
            })
            .await;
            if *self.notice.peek() == text {
                self.notice.set(String::new());
            }
        });
    }
    fn commit(mut self, f: impl FnOnce(&mut Vault)) -> bool {
        let mut copy = self.vault.peek().clone();
        f(&mut copy);
        let ok = self.store.peek().as_ref().is_some_and(|s| {
            s.lock()
                .map(|store| store.save(&copy).is_ok())
                .unwrap_or(false)
        });
        if ok {
            self.vault.set(copy);
        } else {
            self.msg("save_failed");
        }
        ok
    }
    fn open(mut self, key: String) {
        self.go("sessions");
        self.current.set(key);
    }
    fn start(mut self, mut login: Login) {
        login.pin = self
            .vault
            .peek()
            .pins
            .iter()
            .find(|p| p.endpoint == login.host.endpoint())
            .cloned();
        let key = id();
        self.tabs.write().push(Tab {
            key: key.clone(),
            login,
            status: "connecting",
            tx: None,
        });
        self.show(Dialog::None);
        self.open(key);
    }
    fn connect(self, h: Host) {
        let cred = self
            .vault
            .peek()
            .credentials
            .iter()
            .find(|c| Some(&c.id) == h.credential_id.as_ref())
            .cloned();
        if let Some(cred) = cred {
            self.start(Login {
                host: h,
                cred,
                pin: None,
            });
        } else {
            self.show(Dialog::Connect(Some(h)));
        }
    }
    fn close(mut self, k: &str) {
        let h = self
            .tabs
            .peek()
            .iter()
            .find(|t| t.key == k && t.status == "connected")
            .map(|t| t.login.host.clone());
        if let Some(h) = h {
            self.commit(|v| v.record(&h, "disconnected_event"));
        }
        self.tabs.write().retain(|t| t.key != k);
        if self.current.peek().as_str() == k {
            let next = self.tabs.peek().last().map(|t| t.key.clone());
            if let Some(key) = next {
                self.open(key)
            } else {
                self.go("all_hosts");
                self.current.set(String::new())
            }
        }
    }
    fn lock(mut self) {
        self.go("all_hosts");
        self.show(Dialog::None);
        self.tabs.write().clear();
        self.current.set(String::new());
        self.store.set(None);
        self.vault.set(Vault::default());
    }
    fn request_lock(self) {
        if !self.vault.peek().preferences.vault_password {
            return;
        }
        if self.tabs.peek().is_empty() {
            self.lock()
        } else {
            self.show(Dialog::Confirm("lock", String::new()))
        }
    }
}
fn use_cx() -> Cx {
    use_context::<Cx>()
}
fn use_workspace() -> Cx {
    let cx = Cx {
        store: use_signal(|| None),
        vault: use_signal(Vault::default),
        page: use_signal(|| "all_hosts"),
        group: use_signal(String::new),
        notice: use_signal(String::new),
        dialog: use_signal(|| Dialog::None),
        tabs: use_signal(Vec::new),
        current: use_signal(String::new),
        busy: use_signal(|| false),
        full: use_signal(|| false),
    };
    use_context_provider(|| cx);
    cx
}
#[allow(non_snake_case)]
pub fn App() -> Element {
    let mut cx = use_workspace();
    let prefs = cx.vault.read().preferences.clone();
    #[cfg(all(not(test), any(windows, target_os = "macos")))]
    dioxus::desktop::window().set_content_protection(prefs.secure_screen);
    // Native title bar follows the app appearance, like CCloud-GUI: dark in
    // dark mode, light in light mode, and the system choice in system mode.
    #[cfg(not(test))]
    dioxus::desktop::window().set_theme(match prefs.appearance.as_str() {
        "LIGHT" => Some(dioxus::desktop::tao::window::Theme::Light),
        "SYSTEM" => None,
        _ => Some(dioxus::desktop::tao::window::Theme::Dark),
    });
    let dir = if matches!(prefs.language.as_str(), "ar" | "fa") {
        "rtl"
    } else {
        "ltr"
    };
    let theme = prefs.appearance.to_lowercase();
    let unlocked = cx.store.read().is_some();
    let page = (cx.page)();
    let notice = (cx.notice)();
    let focus = if (cx.full)() { "focus" } else { "" };
    rsx! {
        div {
            class: "app {theme} {focus}",
            dir,
            lang: "{prefs.language}",
            onkeydown: move |e| {
                if (cx.busy)() {
                    return;
                }
                if e.key() == Key::Escape {
                    if *cx.dialog.peek() != Dialog::None {
                        cx.show(Dialog::None)
                    } else {
                        cx.full.set(false)
                    }
                }
                if unlocked && *cx.dialog.peek() == Dialog::None
                    && (e.modifiers().ctrl() || e.modifiers().meta()) && e.modifiers().shift()
                {
                    match e.code() {
                        Code::KeyL => cx.request_lock(),
                        Code::KeyN => cx.show(Dialog::Host(Host::default())),
                        Code::KeyK => cx.show(Dialog::Connect(None)),
                        _ => {}
                    }
                }
            },
            if !unlocked {
                Unlock {}
            } else {
                fleet::Sidebar {}
                main {
                    if page != "sessions" {
                        fleet::Header {}
                        if matches!(page, "all_hosts" | "connected" | "favorites" | "groups") {
                            fleet::Fleet {}
                        } else if page == "settings" {
                            tools::Settings {}
                        } else {
                            tools::Toolkit { key: "{page}" }
                        }
                    }
                    if page == "sessions" && cx.tabs.read().is_empty() {
                        Empty {
                            icon: "square-terminal",
                            title: cx.t("no_sessions"),
                            detail: cx.t("no_sessions_detail"),
                            Button { onclick: move |_| cx.show(Dialog::Connect(None)),
                                "{cx.t(\"quick_connect\")}"
                            }
                        }
                    }
                    for tab in cx.tabs.read().iter() {
                        session::SessionView {
                            key: "{tab.key}",
                            uid: tab.key.clone(),
                            visible: page == "sessions" && *cx.current.read() == tab.key,
                        }
                    }
                }
                if *cx.dialog.read() != Dialog::None {
                    dialogs::Modal {}
                }
            }
            if !notice.is_empty() {
                button {
                    class: "toast",
                    onclick: move |_| cx.notice.set(String::new()),
                    Icon { name: "circle-alert" }
                    "{notice}"
                    Icon { name: "x" }
                }
            }
            if (cx.busy)() {
                div { class: "veil",
                    span { class: "spin" }
                    "{cx.t(\"working\")}"
                }
            }
        }
    }
}
#[component]
fn Unlock() -> Element {
    let mut cx = use_cx();
    let create = storage::location().is_ok_and(|f| !f.exists());
    // With the vault password disabled in Settings, open straight away with
    // the device key; any failure falls back to the passphrase form below.
    let mut tried = use_signal(|| false);
    use_effect(move || {
        if tried() {
            return;
        }
        tried.set(true);
        if let Ok(file) = storage::location()
            && file.exists()
            && !storage::password_required(&file)
        {
            cx.busy.set(true);
            spawn(async move {
                let r = worker(move || storage::Store::open_auto(file)).await;
                cx.busy.set(false);
                if let Ok((s, v)) = r {
                    cx.notice.set(String::new());
                    let reconcile = v.preferences.vault_password;
                    cx.vault.set(v);
                    cx.store.set(Some(Arc::new(Mutex::new(s))));
                    if reconcile {
                        // Crash recovery: device key opened the vault, so the
                        // stored preference must agree that no password is set.
                        cx.commit(|v| v.preferences.vault_password = false);
                    }
                }
            });
        }
    });
    let title = if create {
        "Create your vault"
    } else {
        "Unlock your vault"
    };
    let subtitle = if create {
        "Choose a local passphrase to protect your hosts, private keys and passwords."
    } else {
        "Enter your passphrase to open Vesper on this device."
    };
    let submit = if create { "Create vault" } else { "Unlock" };
    rsx! {
        div { class: "gate",
            section { class: "gate-art",
                Logo {}
                div {
                    class: "orbit",
                    dangerous_inner_html: include_str!("../../assets/orbit.svg"),
                }
                div { class: "slogan",
                    "One workspace for"
                    br {}
                    span { "your servers." }
                }
            }
            section { class: "gate-main",
                form {
                    autocomplete: "off",
                    onsubmit: move |e| {
                        e.prevent_default();
                        let p = Zeroizing::new(value(&e, "pass"));
                        if create && (p.chars().count() < 12 || p.as_str() != value(&e, "confirm")) {
                            cx.msg("Use at least 12 characters and match both passphrases.");
                            return;
                        }
                        cx.busy.set(true);
                        spawn(async move {
                            let r = worker(move || Store::open(storage::location()?, &p, create)).await;
                            cx.busy.set(false);
                            match r {
                                Ok((s, v)) => {
                                    cx.notice.set(String::new());
                                    cx.vault.set(v);
                                    cx.store.set(Some(Arc::new(Mutex::new(s))));
                                }
                                Err(_) => {
                                    cx.msg(
                                        "Unable to open the vault. Check the passphrase and close any other Vesper window.",
                                    )
                                }
                            }
                        });
                    },
                    div { class: "tile",
                        Icon { name: "lock-keyhole" }
                    }
                    h1 { "{title}" }
                    p { "{subtitle}" }
                    label {
                        "Vault passphrase"
                        input {
                            autofocus: true,
                            name: "pass",
                            r#type: "password",
                            autocomplete: "new-password",
                            required: true,
                            placeholder: if create { "12 or more characters" } else { "Passphrase" },
                        }
                    }
                    if create {
                        label {
                            "Confirm passphrase"
                            input {
                                name: "confirm",
                                r#type: "password",
                                autocomplete: "new-password",
                                required: true,
                                placeholder: "Repeat passphrase",
                            }
                        }
                    }
                    Button { button_type: "submit", class: "wide",
                        "{submit}"
                        Icon { name: "arrow-right" }
                    }
                    if create {
                        p { class: "fine",
                            "Keep this passphrase safe. It cannot be recovered. You can import an Android backup after setup."
                        }
                    }
                    div { class: "local",
                        Icon { name: "shield-check" }
                        "Local storage only"
                    }
                }
            }
        }
    }
}
