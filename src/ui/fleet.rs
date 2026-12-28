use super::*;
#[component]
pub(super) fn Sidebar() -> Element {
    let mut cx = use_cx();
    let page = (cx.page)();
    let group = (cx.group)();
    let v = cx.vault.read();
    let tabs = cx.tabs.read();
    let connected = tabs.iter().filter(|t| t.status == "connected").count();
    let nav = |k: &'static str, icon: &str, n: Option<usize>| {
        let style = if k == page { "nav chosen" } else { "nav" };
        rsx! {
            button { class: "{style}", onclick: move |_| cx.go(k),
                Icon { name: icon }
                span { "{cx.t(k)}" }
                if let Some(n) = n {
                    small { "{n}" }
                }
            }
        }
    };
    rsx! {
        aside {
            Logo {}
            div { class: "sidebar-scroll",
                div { class: "caption", "{cx.t(\"fleet\")}" }
                {nav("all_hosts", "server", Some(v.hosts.len()))}
                {nav("favorites", "star", Some(v.hosts.iter().filter(|h| h.favorite).count()))}
                {nav("connected", "radio", Some(connected))}
                {nav("sessions", "square-terminal", Some(tabs.len()))}
                div { class: "caption",
                    "{cx.t(\"groups\")}"
                    Action {
                        icon: "plus",
                        title: cx.t("new_group"),
                        onclick: move |_| cx.show(Dialog::Group),
                    }
                }
                if v.groups.is_empty() {
                    button {
                        class: "nav new",
                        onclick: move |_| cx.show(Dialog::Group),
                        Icon { name: "folder-plus" }
                        "{cx.t(\"new_group\")}"
                    }
                }
                for (i, g) in v.groups.iter().enumerate() {
                    {
                        let g = g.clone();
                        let to = g.clone();
                        let color = ["#69dbb0", "#ada4fc", "#efb96b", "#72b7ff", "#f08eab"][i % 5];
                        let class = if page == "groups" && g == group { "nav chosen" } else { "nav" };
                        rsx! {
                            button {
                                class,
                                onclick: move |_| {
                                    cx.go("groups");
                                    cx.group.set(to.clone());
                                },
                                i { class: "dot", style: "background:{color}" }
                                span { "{g}" }
                                small { "{v.hosts.iter().filter(|h|h.group==g).count()}" }
                            }
                        }
                    }
                }
                div { class: "caption", "{cx.t(\"toolkit\")}" }
                {nav("snippets", "braces", None)}
                {nav("credentials", "key-round", None)}
                {nav("known_hosts", "shield-check", None)}
                {nav("activity", "history", None)}
            }
            div { class: "sidefoot",
                {nav("settings", "settings", None)}
                if cx.vault.read().preferences.vault_password {
                    button {
                        class: "nav",
                        title: "Ctrl / ⌘ + Shift + L",
                        onclick: move |_| cx.request_lock(),
                        Icon { name: "lock-keyhole" }
                        "{cx.t(\"lock_vault\")}"
                    }
                }
            }
        }
    }
}
#[component]
pub(super) fn Header() -> Element {
    let cx = use_cx();
    let p = (cx.page)();
    let hide = cx.vault.read().preferences.hide_ip;
    let title = if p == "groups" { (cx.group)() } else { cx.t(p) };
    let root = if matches!(p, "credentials" | "snippets" | "activity" | "known_hosts") {
        "toolkit"
    } else {
        "fleet"
    };
    rsx! {
        header {
            span { class: "crumb",
                Icon { name: "panels-top-left" }
                "{cx.t(root)}"
                Icon { name: "chevron-right" }
                b { "{title}" }
            }
            div { class: "push" }
            Action {
                icon: if hide { "eye-off" } else { "eye" },
                title: cx.t("hide_ip"),
                active: hide,
                onclick: move |_| {
                    cx.commit(|v| v.preferences.hide_ip = !hide);
                },
            }
            Button {
                variant: Outline,
                onclick: move |_| cx.show(Dialog::Connect(None)),
                Icon { name: "zap" }
                "{cx.t(\"quick_connect\")}"
            }
            Button { onclick: move |_| cx.show(Dialog::Host(Host::default())),
                Icon { name: "plus" }
                "{cx.t(\"new_host\")}"
            }
        }
    }
}
#[component]
pub(super) fn Fleet() -> Element {
    let cx = use_cx();
    let mut search = use_signal(String::new);
    let mut grid = use_signal(|| true);
    let mut sort = use_signal(|| "recent".to_string());
    let page = (cx.page)();
    let group = (cx.group)();
    let q = search().to_lowercase();
    let v = cx.vault.read();
    let tabs = cx.tabs.read();
    let title = if page == "groups" {
        group.clone()
    } else {
        cx.t(page)
    };
    let mut hosts = v
        .hosts
        .iter()
        .filter(|h| {
            let ok = match page {
                "favorites" => h.favorite,
                "groups" => h.group == group,
                "connected" => tabs
                    .iter()
                    .any(|t| t.login.host.id == h.id && t.status == "connected"),
                _ => true,
            };
            ok && [&h.name, &h.address, &h.user, &h.group, &h.os, &h.notes]
                .iter()
                .any(|s| s.to_lowercase().contains(&q))
        })
        .cloned()
        .collect::<Vec<_>>();
    match sort().as_str() {
        "name" => hosts.sort_by_cached_key(|h| h.name.to_lowercase()),
        "group" => hosts.sort_by_cached_key(|h| h.group.to_lowercase()),
        _ => hosts.sort_by_key(|h| std::cmp::Reverse(h.last_used)),
    }
    let layout = if grid() { "cards" } else { "rows" };
    rsx! {
        section { class: "content",
            div { class: "heading",
                h1 { "{title}" }
                Badge { "{hosts.len()}" }
                if page == "groups" {
                    Action {
                        icon: "trash-2",
                        title: cx.t("delete"),
                        onclick: move |_| cx.show(Dialog::Confirm("group", group.clone())),
                    }
                }
            }
            div { class: "filters",
                div { class: "search",
                    Icon { name: "search" }
                    input {
                        placeholder: cx.t("search_hosts"),
                        value: "{search}",
                        oninput: move |e| search.set(e.value()),
                    }
                    if !q.is_empty() {
                        Action {
                            title: cx.t("clear"),
                            icon: "x",
                            onclick: move |_| search.set(String::new()),
                        }
                    }
                }
                div { class: "push" }
                div { class: "sort",
                    Icon { name: "arrow-down-up" }
                    select {
                        title: cx.t("sort"),
                        value: "{sort}",
                        onchange: move |e| sort.set(e.value()),
                        for k in ["recent", "name", "group"] {
                            option { value: k, "{cx.t(k)}" }
                        }
                    }
                }
                div { class: "switcher",
                    Action {
                        icon: "layout-grid",
                        active: grid(),
                        title: "Grid",
                        onclick: move |_| grid.set(true),
                    }
                    Action {
                        icon: "list",
                        active: !grid(),
                        title: "List",
                        onclick: move |_| grid.set(false),
                    }
                }
            }
            if hosts.is_empty() {
                if v.hosts.is_empty() {
                    Empty {
                        icon: "server",
                        title: cx.t("no_hosts"),
                        detail: cx.t("no_hosts_detail"),
                        div { class: "line",
                            Button { onclick: move |_| cx.show(Dialog::Host(Host::default())),
                                Icon { name: "plus" }
                                "{cx.t(\"new_host\")}"
                            }
                            Button {
                                variant: Outline,
                                onclick: move |_| cx.show(Dialog::Backup(true)),
                                Icon { name: "download" }
                                "{cx.t(\"restore\")}"
                            }
                        }
                    }
                } else {
                    Empty { icon: "search", title: cx.t("no_results"),
                        Button {
                            variant: Outline,
                            onclick: move |_| {
                                search.set(String::new());
                                cx.go("all_hosts")
                            },
                            "{cx.t(\"reset_filters\")}"
                        }
                    }
                }
            }
            div { class: "{layout}",
                for h in hosts {
                    HostCard { key: "{h.id}", host: h }
                }
            }
        }
    }
}
#[component]
fn HostCard(host: Host) -> Element {
    let cx = use_cx();
    let mut menu = use_signal(|| false);
    let hide = cx.vault.read().preferences.hide_ip;
    let h = host.clone();
    let os = &SYSTEMS[&h.os];
    let color = &os[2];
    let mark = &os[1];
    let name = &os[0];
    let label = h.label(hide);
    let address = h.summary(hide);
    let tab = cx
        .tabs
        .read()
        .iter()
        .find(|t| t.login.host.id == h.id && t.status == "connected")
        .map(|t| t.key.clone());
    let live = tab.is_some();
    let (a, b, c, d, e) = (h.id.clone(), h.clone(), h.clone(), h.id.clone(), h.clone());
    let action = if live { "resume_session" } else { "connect" };
    let shown = if live {
        cx.t("connected")
    } else {
        age(h.last_used)
    };
    let star = if h.favorite { "star on" } else { "star" };
    rsx! {
        article { class: "host",
            div { class: "host-top",
                span { class: "os", style: "--os:{color}", title: "{name}", "{mark}" }
                div { class: "details",
                    h3 { title: "{label}", "{label}" }
                    small { "{name}" }
                }
                div { class: "push" }
                span { class: star,
                    Action {
                        icon: "star",
                        title: cx.t("favorite"),
                        onclick: move |_| {
                            cx.commit(|v| {
                                if let Some(h) = v.hosts.iter_mut().find(|h| h.id == a) {
                                    h.favorite = !h.favorite;
                                }
                            });
                        },
                    }
                }
                Action {
                    icon: "ellipsis",
                    title: cx.t("more"),
                    onclick: move |_| menu.toggle(),
                }
                if menu() {
                    div { class: "dismiss", onclick: move |_| menu.set(false) }
                    div { class: "pop",
                        button {
                            onclick: move |_| {
                                menu.set(false);
                                cx.show(Dialog::Host(b.clone()))
                            },
                            Icon { name: "pencil" }
                            "{cx.t(\"edit\")}"
                        }
                        button {
                            onclick: move |_| {
                                menu.set(false);
                                cx.connect(c.clone())
                            },
                            Icon { name: "square-terminal" }
                            "{cx.t(\"new_session\")}"
                        }
                        button {
                            class: "red",
                            onclick: move |_| {
                                menu.set(false);
                                cx.show(Dialog::Confirm("host", d.clone()))
                            },
                            Icon { name: "trash-2" }
                            "{cx.t(\"delete\")}"
                        }
                    }
                }
            }
            div { class: "address", dir: "ltr",
                Icon { name: "terminal" }
                code { "{address}" }
            }
            div { class: "meta",
                if !h.group.is_empty() {
                    Badge {
                        Icon { name: "folder" }
                        "{h.group}"
                    }
                }
                if !h.notes.is_empty() {
                    span { class: "truncate", title: "{h.notes}", "{h.notes}" }
                }
            }
            div { class: "host-bottom",
                if live {
                    span { class: "green",
                        i { class: "dot" }
                        "{shown}"
                    }
                } else if h.last_used != 0 {
                    small {
                        Icon { name: "clock-3" }
                        "{shown}"
                    }
                } else {
                    small {
                        Icon { name: "key-round" }
                        if h.credential_id.is_some() {
                            "{cx.t(\"saved_credential\")}"
                        } else {
                            "SSH"
                        }
                    }
                }
                div { class: "push" }
                Button {
                    variant: Ghost,
                    class: "connect",
                    onclick: move |_| if let Some(k) = &tab { cx.open(k.clone()) } else { cx.connect(e.clone()) },
                    "{cx.t(action)}"
                    Icon { name: "arrow-up-right" }
                }
            }
        }
    }
}
