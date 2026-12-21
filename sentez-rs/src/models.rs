//! Model listesi ve adlandırma (NVIDIA NIM eşlemesi dahil).
use crate::model::Provider;

#[derive(Clone, Debug, PartialEq)]
pub struct ApiModel {
    pub id: String,
    pub image: bool,
}

fn m(id: &str, image: bool) -> ApiModel {
    ApiModel { id: id.into(), image }
}

pub fn fallback_models() -> Vec<ApiModel> {
    vec![
        m("sentez-flow-1", false),
        m("sentez-flow-2", false),
        m("sentez-flow-3", false),
        m("sentez-wave-1", false),
        m("sentez-wave-2", false),
        m("sentez-snap-1", false),
        m("sentez-snap-2", false),
        m("fotosentez-1", true),
    ]
}

/// NIM modunda seçilebilir modeller (görsel üretimi yok).
pub fn nim_models() -> Vec<ApiModel> {
    vec![
        m("sentez-snap-1", false),
        m("sentez-snap-2", false),
        m("sentez-flow-1", false),
        m("sentez-flow-2", false),
        m("sentez-flow-3", false),
        m("sentez-wave-1", false),
        m("sentez-wave-2", false),
    ]
}

/// Sentez model kimliği → gerçek NVIDIA NIM model kimliği.
pub fn real_model_id(provider: Provider, id: &str) -> String {
    if provider != Provider::Nvidia {
        return id.to_string();
    }
    match id {
        "sentez-snap-1" => "nvidia/nemotron-3.5-lightning-30b-a3b",
        "sentez-snap-2" => "nvidia/nemotron-3.5-bolt-e4b",
        "sentez-flow-1" => "z-ai/glm-5.3-flash",
        "sentez-flow-2" => "minimaxai/minimax-m3.1-flash",
        "sentez-flow-3" => "nvidia/nemotron-3-nano-omni-30b-a3b-reasoning",
        "sentez-wave-1" => "nvidia/nemotron-3.5-super-vl-120b-a12b",
        "sentez-wave-2" => "qwen/qwen4-35b-a3b",
        other => other,
    }
    .to_string()
}

/// "sentez-wave-1" -> "Wave 1", "fotosentez-1" -> "Foto 1"
pub fn pretty_name(id: &str) -> String {
    let id = id.strip_prefix("sentez-").unwrap_or(id);
    let id = if let Some(r) = id.strip_prefix("fotosentez") { format!("foto{r}") } else { id.to_string() };
    id.split('-')
        .filter(|p| !p.is_empty())
        .map(|p| {
            let mut c = p.chars();
            match c.next() {
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn family(id: &str) -> &'static str {
    if id.contains("flow") {
        "flow"
    } else if id.contains("wave") {
        "wave"
    } else if id.contains("snap") {
        "snap"
    } else if id.starts_with("foto") {
        "foto"
    } else {
        "other"
    }
}

pub fn thinks(id: &str) -> bool {
    family(id) == "wave" || id == "sentez-flow-3"
}
