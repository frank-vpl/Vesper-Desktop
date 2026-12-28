use super::*;
use files::{Item, Listing, Op, Progress};
#[derive(Clone, Copy)]
struct Browser {
    dir: Signal<Listing>,
    busy: Signal<bool>,
    progress: Signal<Option<Progress>>,
    stop: Signal<ssh::Stop>,
    prompt: Signal<Option<(&'static str, Option<Item>)>>,
}
impl Browser {
    fn run(mut self, cx: Cx, login: Login, path: String, op: Op) {
        if *self.busy.peek() {
            return;
        }
        self.prompt.set(None);
        self.busy.set(true);
        self.progress.set(None);
        let stop = ssh::Stop::default();
        self.stop.set(stop.clone());
        let (tx, rx) = async_channel::bounded(2);
        spawn(async move {
            while let Ok(p) = rx.recv().await {
                if *self.busy.peek() {
                    self.progress.set(Some(p));
                }
            }
        });
        spawn(async move {
            let flag = stop.clone();
            let result = worker(move || {
                files::perform(&login.auxiliary()?.sftp()?, &path, op, &flag, |p| {
                    let _ = tx.try_send(p);
                })
            })
            .await;
            self.busy.set(false);
            self.progress.set(None);
            match result {
                Ok(list) => self.dir.set(list),
                Err(_) if ssh::stopped(&stop) => cx.msg("transfer_cancelled"),
                Err(_) => cx.msg("operation_failed"),
            }
        });
    }
}
#[component]
pub(super) fn Panels(
    uid: String,
    panel: String,
    mut tunnels: Signal<Vec<tunnel::Tunnel>>,
) -> Element {
    let cx = use_cx();
    let login = use_hook(|| {
        cx.tabs
            .peek()
            .iter()
            .find(|t| t.key == uid)
            .unwrap()
            .login
            .clone()
    });
    let mut stats = use_signal(String::new);
    let mut q = use_signal(String::new);
    let mut b = Browser {
        dir: use_signal(Listing::default),
        busy: use_signal(|| false),
        progress: use_signal(|| None),
        stop: use_signal(ssh::Stop::default),
        prompt: use_signal(|| None),
    };
    use_drop(move || ssh::cancel(&b.stop.peek()));
    let path = b.dir.read().path.clone();
    let dir = if path.is_empty() {
        ".".to_string()
    } else {
        path
    };
    let (a, c, d, e, f, g) = (
        login.clone(),
        login.clone(),
        login.clone(),
        login.clone(),
        login.clone(),
        login.clone(),
    );
    let (here, upload_path, form_path) = (dir.clone(), dir.clone(), dir.clone());
    let up = dir
        .rsplit_once('/')
        .map(|x| x.0)
        .filter(|s| !s.is_empty())
        .unwrap_or("/")
        .to_string();
    rsx! {
        if panel == "metrics" {
            section { class: "content",
                h1 { "{cx.t(\"metrics\")}" }
                p { "{cx.t(\"metrics_detail\")}" }
                Button {
                    onclick: move |_| {
                        let l = a.clone();
                        stats.set(cx.t("working"));
                        spawn(async move {
                            stats
                                .set(
                                    worker(move || ssh::metrics(&l.auxiliary()?))
                                        .await
                                        .unwrap_or_else(|_| cx.t("operation_failed")),
                                );
                        });
                    },
                    "{cx.t(\"refresh\")}"
                }
                div { class: "preferences",
                    for line in stats.read().lines() {
                        if let Some((k, v)) = line.split_once('=') {
                            div { class: "entry",
                                small { "{k}" }
                                code { "{v}" }
                            }
                        }
                    }
                }
            }
        } else if panel == "tunnels" {
            section { class: "content",
                h1 { "{cx.t(\"tunnels\")}" }
                p { "127.0.0.1 · TCP" }
                form {
                    class: "line",
                    onsubmit: move |event| {
                        event.prevent_default();
                        let port = |k| value(&event, k).parse::<u16>().unwrap_or(0);
                        match tunnel::open(
                            c.clone(),
                            port("local"),
                            value(&event, "host"),
                            port("port"),
                        ) {
                            Ok(t) => tunnels.write().push(t),
                            Err(_) => cx.msg("operation_failed"),
                        }
                    },
                    input {
                        name: "local",
                        r#type: "number",
                        min: "1",
                        max: "65535",
                        required: true,
                        placeholder: cx.t("local_port"),
                    }
                    input { name: "host", value: "127.0.0.1", required: true }
                    input {
                        name: "port",
                        r#type: "number",
                        min: "1",
                        max: "65535",
                        required: true,
                        placeholder: cx.t("remote_port"),
                    }
                    Button { button_type: "submit", "{cx.t(\"add_tunnel\")}" }
                }
                for t in tunnels.read().iter() {
                    {
                        let port = t.port;
                        rsx! {
                            div { class: "entry",
                                code { dir: "ltr", "127.0.0.1:{port} → {t.target}" }
                                div { class: "push" }
                                Button {
                                    variant: Outline,
                                    onclick: move |_| tunnels.write().retain(|t| t.port != port),
                                    "{cx.t(\"remove\")}"
                                }
                            }
                        }
                    }
                }
            }
        } else if panel == "files" {
            section {
                class: "content",
                onmounted: move |_| {
                    if b.dir.peek().path.is_empty() {
                        b.run(cx, d.clone(), ".".into(), Op::List)
                    }
                },
                div { class: "heading",
                    h1 { "SFTP" }
                    div { class: "push" }
                    Button {
                        variant: Outline,
                        onclick: move |_| b.prompt.set(Some(("new_folder", None))),
                        "{cx.t(\"new_folder\")}"
                    }
                    Button {
                        onclick: move |_| {
                            let l = e.clone();
                            let p = upload_path.clone();
                            spawn(async move {
                                if let Some(paths) = rfd::AsyncFileDialog::new().pick_files().await {
                                    b.run(
                                        cx,
                                        l,
                                        p,
                                        Op::Upload(paths.into_iter().map(|x| x.path().to_owned()).collect()),
                                    )
                                }
                            });
                        },
                        "{cx.t(\"upload\")}"
                    }
                }
                div { class: "line",
                    Action {
                        icon: "arrow-up",
                        title: cx.t("parent_directory"),
                        onclick: move |_| b.run(cx, f.clone(), up.clone(), Op::List),
                    }
                    code { "{dir}" }
                    Action {
                        icon: "refresh-cw",
                        title: cx.t("refresh"),
                        onclick: move |_| b.run(cx, g.clone(), here.clone(), Op::List),
                    }
                    input {
                        placeholder: cx.t("search_files"),
                        oninput: move |e| q.set(e.value()),
                    }
                }
                if (b.busy)() {
                    div { class: "entry",
                        if let Some(pr) = (b.progress)() {
                            progress { max: "{pr.size}", value: "{pr.done}" }
                            small { "{pr.done} / {pr.size} B · {pr.speed} B/s" }
                        } else {
                            "{cx.t(\"working\")}"
                        }
                        Action {
                            icon: "x",
                            title: cx.t("cancel_transfer"),
                            onclick: move |_| ssh::cancel(&b.stop.peek()),
                        }
                    }
                }
                for item in b.dir
                    .read()
                    .items
                    .iter()
                    .filter(|i| i.name.to_lowercase().contains(&q().to_lowercase()))
                {
                    {
                        let l = login.clone();
                        let path = item.path.clone();
                        let dl = item.clone();
                        let dl_login = login.clone();
                        let p = dir.clone();
                        rsx! {
                            div { class: "entry",
                                button {
                                    class: "line",
                                    disabled: !item.dir,
                                    onclick: move |_| b.run(cx, l.clone(), path.clone(), Op::List),
                                    Icon { name: if item.dir { "folder" } else { "file-text" } }
                                    "{item.name}"
                                }
                                div { class: "push" }
                                if item.regular {
                                    small { "{item.size} B" }
                                    Action {
                                        icon: "download",
                                        title: cx.t("download"),
                                        onclick: move |_| {
                                            let i = dl.clone();
                                            let l = dl_login.clone();
                                            let p = p.clone();
                                            spawn(async move {
                                                if let Some(file) = rfd::AsyncFileDialog::new()
                                                    .set_file_name(&i.name)
                                                    .save_file()
                                                    .await
                                                {
                                                    b.run(cx, l, p, Op::Download(i, file.path().to_owned()))
                                                }
                                            });
                                        },
                                    }
                                }
                                for (k, icon) in [
                                    ("rename", "pencil"),
                                    ("move", "folder-input"),
                                    ("copy", "copy"),
                                    ("delete", "trash-2"),
                                ]
                                {
                                    if k != "copy" || item.regular {
                                        {
                                            let i = item.clone();
                                            rsx! {
                                                Action {
                                                    icon,
                                                    title: cx.t(k),
                                                    onclick: move |_| b.prompt.set(Some((k, Some(i.clone())))),
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                if let Some((kind, selected)) = (b.prompt)() {
                    {
                        let label = selected.as_ref().map(|i| i.name.clone()).unwrap_or_default();
                        let l = login.clone();
                        rsx! {
                            div { class: "veil",
                                form {
                                    class: "modal",
                                    onsubmit: move |event| {
                                        event.prevent_default();
                                        let name = value(&event, "name");
                                        let op = match (kind, selected.clone()) {
                                            ("new_folder", _) => Op::Create(name),
                                            ("rename", Some(i)) => {
                                                match files::child(&form_path, &name) {
                                                    Ok(dst) => Op::Move(i, dst),
                                                    Err(_) => {
                                                        cx.msg("invalid_name");
                                                        return;
                                                    }
                                                }
                                            }
                                            ("move", Some(i)) => Op::Move(i, name),
                                            ("copy", Some(i)) => Op::Copy(i, name),
                                            ("delete", Some(i)) => Op::Delete(i),
                                            _ => return,
                                        };
                                        b.run(cx, l.clone(), form_path.clone(), op);
                                    },
                                    h2 { "{cx.t(kind)}" }
                                    code { "{label}" }
                                    if kind == "delete" {
                                        p { "{cx.t(\"delete_remote_warning\")}" }
                                    } else {
                                        input {
                                            name: "name",
                                            required: true,
                                            placeholder: if kind == "rename" || kind == "new_folder" { cx.t("new_name") } else { cx.t("destination_path") },
                                        }
                                    }
                                    div { class: "buttons",
                                        Button { variant: Outline, onclick: move |_| b.prompt.set(None), "{cx.t(\"cancel\")}" }
                                        Button { button_type: "submit", "{cx.t(\"confirm\")}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
