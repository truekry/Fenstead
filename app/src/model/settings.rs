//! Endpoint, model, context window and the prompts the author can edit.

use super::*;

#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct AiSettings {
    #[serde(default = "default_base")]
    pub base_url: String,
    /// The key as it is used. It is never written to `config.json`; only the
    /// sealed form below is.
    #[serde(default, skip_serializing)]
    pub api_key: String,
    /// The same key, sealed for this machine and this data folder. An older
    /// file's plain `api_key` is still read and sealed on the next save.
    #[serde(default)]
    pub api_key_sealed: String,
    #[serde(default = "default_model")]
    pub model: String,
    #[serde(default = "default_temperature")]
    pub temperature: f32,
    /// Nucleus sampling: keep the most likely tokens until their combined
    /// chance reaches this. 1.0 keeps everything.
    #[serde(default = "default_top_p")]
    pub top_p: f32,
    /// Keep only the K most likely tokens. 0 turns the limit off.
    #[serde(default)]
    pub top_k: u32,
    /// Drop tokens whose chance is below this fraction of the best token.
    /// 0 turns the rule off.
    #[serde(default)]
    pub min_p: f32,
    /// Keep tokens at least this fraction as likely as the best one.
    /// 0 turns the rule off.
    #[serde(default)]
    pub top_a: f32,
    /// Penalise tokens that already appeared. 1.0 is neutral.
    #[serde(default = "default_repetition_penalty")]
    pub repetition_penalty: f32,
    /// Penalise tokens by how often they already appeared. 0.0 is neutral.
    #[serde(default)]
    pub frequency_penalty: f32,
    /// Penalise tokens that already appeared at all. 0.0 is neutral.
    #[serde(default)]
    pub presence_penalty: f32,
    #[serde(default = "default_max_tokens")]
    pub max_tokens: u32,
    #[serde(default = "default_summary_window")]
    pub summary_window: usize,
    /// How many words of the chapter one summary block holds. A block always
    /// ends at a sentence, so it may run slightly over this limit rather than
    /// cut a sentence in half.
    #[serde(default = "default_summary_block_size")]
    pub summary_block_size: usize,
    /// The context window the endpoint reported, in tokens. Zero means it did
    /// not say, and Folio sends its usual reply length.
    #[serde(default)]
    pub context_limit: usize,
    /// What each AI function is asked to do, and how long its answer should be.
    /// Older libraries have no such block and get the built-in prompts.
    #[serde(default)]
    pub prompts: PromptSettings,
    /// Words and phrases the author never wants to read again. Only the ones
    /// switched on travel in the prose prompts.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub banned_phrases: Vec<BannedPhrase>,
}

/// One banned phrase. `on` switches it into the prompt without deleting it.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct BannedPhrase {
    pub text: String,
    #[serde(default = "default_on")]
    pub on: bool,
}

fn default_on() -> bool {
    true
}

/// The instruction for one AI function, as the author left it. An empty text
/// means "use the built-in default", so a later version can still improve its
/// own wording. A missing word target means the same; a target of zero turns
/// the length request off for this function.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct PromptSetting {
    #[serde(default)]
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub words: Option<u32>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct PromptSettings {
    /// The order the writing blocks are assembled in. Empty means the built-in
    /// standard order; unknown or duplicated names are ignored when read.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub order: Vec<String>,
    /// Blocks the author switched off in the writing layout. They are skipped
    /// when a continuation is built. The task block can never appear here.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub disabled: Vec<String>,
    /// The same two settings for the assistant's own layout. Older files have
    /// none and get the standard chat order with every block switched on.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub chat_order: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub chat_disabled: Vec<String>,
    #[serde(default)]
    pub summary: PromptSetting,
    /// The merged chapter summary never falls below this many words, even for
    /// a short chapter. Missing means the built-in minimum.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary_min_words: Option<u32>,
    /// The merged chapter summary may grow to this share of the chapter's own
    /// words, so a long chapter gets a longer memory. Missing means the
    /// built-in percentage.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary_max_percent: Option<u32>,
    #[serde(default, rename = "continue")]
    pub continuing: PromptSetting,
    #[serde(default)]
    pub rewrite: PromptSetting,
    #[serde(default)]
    pub elaborate: PromptSetting,
    #[serde(default)]
    pub brainstorm: PromptSetting,
}

pub(crate) fn default_base() -> String {
    String::new()
}

pub(crate) fn default_model() -> String {
    String::new()
}

pub(crate) fn default_temperature() -> f32 {
    0.8
}

pub(crate) fn default_top_p() -> f32 {
    1.0
}

pub(crate) fn default_repetition_penalty() -> f32 {
    1.0
}

pub(crate) fn default_max_tokens() -> u32 {
    700
}

/// How many earlier chapter summaries travel as themselves. Everything older is
/// condensed into one story-so-far block.
pub const DEFAULT_SUMMARY_WINDOW: usize = 3;

pub const MAX_SUMMARY_WINDOW: usize = 10;

pub(crate) fn default_summary_window() -> usize {
    DEFAULT_SUMMARY_WINDOW
}

/// The default size of one summary block, in words of the source chapter.
pub const DEFAULT_SUMMARY_BLOCK_SIZE: usize = 1200;

pub(crate) fn default_summary_block_size() -> usize {
    DEFAULT_SUMMARY_BLOCK_SIZE
}

impl Default for AiSettings {
    fn default() -> Self {
        Self {
            base_url: default_base(),
            api_key: String::new(),
            api_key_sealed: String::new(),
            model: default_model(),
            temperature: default_temperature(),
            top_p: default_top_p(),
            top_k: 0,
            min_p: 0.0,
            top_a: 0.0,
            repetition_penalty: default_repetition_penalty(),
            frequency_penalty: 0.0,
            presence_penalty: 0.0,
            max_tokens: default_max_tokens(),
            summary_window: default_summary_window(),
            summary_block_size: default_summary_block_size(),
            context_limit: 0,
            prompts: PromptSettings::default(),
            banned_phrases: Vec::new(),
        }
    }
}

/// True for addresses on the author's own machine or network, which usually run
/// an OpenAI-compatible server without any key.
pub fn is_private_address(url: &str) -> bool {
    let host = host_of(url);
    if host.is_empty() {
        return false;
    }
    if host == "localhost"
        || host == "host.docker.internal"
        || host == "::1"
        || host == "[::1]"
        || host.ends_with(".local")
    {
        return true;
    }
    // A bare machine name such as "workstation:5001" is on the network too.
    if !host.contains('.') {
        return true;
    }
    match host.parse::<std::net::Ipv4Addr>() {
        Ok(ip) => ip.is_loopback() || ip.is_private() || ip.is_link_local() || ip.is_unspecified(),
        Err(_) => false,
    }
}

/// The host part of an address, with any scheme, user and port removed.
pub(crate) fn host_of(url: &str) -> String {
    let rest = match url.find("://") {
        Some(at) => &url[at + 3..],
        None => url,
    };
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..end];
    let authority = match authority.rfind('@') {
        Some(at) => &authority[at + 1..],
        None => authority,
    };
    if let Some(close) = authority.find(']') {
        return authority[..=close].to_ascii_lowercase();
    }
    authority
        .split(':')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase()
}

impl AiSettings {
    /// The demo writer stands in when no address is given at all, and when a
    /// cloud service is addressed without a key. A machine on the author's own
    /// network may well run without one.
    pub fn is_demo(&self) -> bool {
        let base = self.base_url.trim();
        if base.is_empty() {
            return true;
        }
        if !self.api_key.trim().is_empty() {
            return false;
        }
        !is_private_address(base)
    }

    pub fn label(&self) -> String {
        if self.is_demo() {
            "Demo writer".to_string()
        } else if self.model.trim().is_empty() {
            "Connected".to_string()
        } else {
            self.model.clone()
        }
    }

    /// The window actually used: a hand-edited library file cannot ask for more
    /// summaries than the settings window offers.
    pub fn recent_window(&self) -> usize {
        self.summary_window.min(MAX_SUMMARY_WINDOW)
    }
}
