//! Adapted from rust-ui/ui app_crates/registry/src/ui (Max Wells, MIT).
//! Use local CSS and desktop events instead of a Tailwind build step.
use super::*;
#[derive(Default, Clone, PartialEq, Eq)]
pub enum ButtonVariant {
    #[default]
    Default,
    Destructive,
    Outline,
    Ghost,
}
impl ButtonVariant {
    const fn as_str(&self) -> &'static str {
        match self {
            Self::Default => "primary",
            Self::Outline => "outline",
            Self::Ghost => "ghost",
            Self::Destructive => "danger",
        }
    }
}
#[component]
pub fn Button(
    #[props(into, optional)] class: Option<String>,
    #[props(default=ButtonVariant::default())] variant: ButtonVariant,
    #[props(optional)] disabled: bool,
    #[props(into, optional)] button_type: Option<String>,
    #[props(optional)] onclick: Option<EventHandler<MouseEvent>>,
    #[props(into, optional)] title: Option<String>,
    children: Element,
) -> Element {
    let merged_class = format!(
        "btn {} {}",
        variant.as_str(),
        class.as_deref().unwrap_or("")
    );
    rsx! {
        button {
            class: "{merged_class}",
            r#type: button_type.as_deref().unwrap_or("button"),
            disabled,
            "aria-label": title.as_deref(),
            title: title.as_deref(),
            onclick: move |e| {
                if let Some(handler) = &onclick {
                    handler.call(e);
                }
            },
            {children}
        }
    }
}
#[component]
pub fn Badge(#[props(into, optional)] class: Option<String>, children: Element) -> Element {
    let merged = format!("badge {}", class.as_deref().unwrap_or(""));
    rsx! {
        span { class: "{merged}", {children} }
    }
}
#[component]
pub fn Icon(name: String) -> Element {
    static ICONS: LazyLock<HashMap<String, String>> =
        LazyLock::new(|| serde_json::from_str(include_str!("../../assets/icons.json")).unwrap());
    let svg = ICONS.get(&name).unwrap_or(&ICONS["server"]);
    rsx! {
        span {
            class: "ico",
            "aria-hidden": "true",
            dangerous_inner_html: "{svg}",
        }
    }
}
#[component]
pub fn Action(
    icon: String,
    title: String,
    onclick: EventHandler<MouseEvent>,
    #[props(default = false)] active: bool,
) -> Element {
    let class = if active { "icon active" } else { "icon" };
    rsx! {
        Button {
            class,
            variant: Ghost,
            title,
            onclick,
            Icon { name: icon }
        }
    }
}
#[component]
pub fn Empty(
    icon: String,
    title: String,
    #[props(default)] detail: String,
    #[props(default)] children: Element,
) -> Element {
    rsx! {
        div { class: "empty",
            div { class: "tile",
                Icon { name: icon }
            }
            h2 { "{title}" }
            p { "{detail}" }
            {children}
        }
    }
}
#[component]
pub fn Logo() -> Element {
    rsx! {
        div { class: "brand",
            span { dangerous_inner_html: include_str!("../../assets/vesper.svg") }
            "Vesper"
            b { "VPS" }
        }
    }
}
pub fn value(e: &FormEvent, k: &str) -> String {
    match e.get_first(k) {
        Some(dioxus::html::FormValue::Text(s)) => s,
        _ => String::new(),
    }
}
pub fn age(ms: i64) -> String {
    if ms == 0 {
        return "—".into();
    }
    let mins = domain::now().saturating_sub(ms).max(0) / 60000;
    if mins < 60 {
        format!("{mins} min")
    } else if mins < 1440 {
        format!("{} h", mins / 60)
    } else {
        format!("{} d", mins / 1440)
    }
}
/// Copy with a localized toast: success key on success, copy_failed otherwise.
pub fn clipboard(cx: Cx, s: &str, success_key: &'static str) {
    let text = s.to_string();
    spawn(async move {
        let mut ev = document::eval(
            "const s=await dioxus.recv();let ok=false;try{const a=document.createElement('textarea');a.value=s;a.style.position='fixed';a.style.opacity='0';document.body.appendChild(a);a.select();ok=document.execCommand('copy');a.remove();}catch(e){ok=false}dioxus.send(ok);",
        );
        let ok = ev.send(text).is_ok() && matches!(ev.recv::<bool>().await, Ok(true));
        cx.msg(if ok { success_key } else { "copy_failed" });
    });
}
