//! The sentences that explain what the AI sees and why a key matters.

use super::*;

/// One line saying what the AI partner can actually see in this chapter, so the
/// window setting never stays abstract.
pub(crate) fn context_caption(recap_chapters: usize, recent: usize) -> String {
    let mut parts: Vec<String> = Vec::new();
    if recap_chapters > 0 {
        parts.push(format!(
            "the story so far ({})",
            plural(recap_chapters, "chapter", "chapters")
        ));
    }
    if recent > 0 {
        parts.push(format!(
            "the last {}",
            plural(recent, "summary", "summaries")
        ));
    }
    if parts.is_empty() {
        return "No earlier chapter is summarized yet — this chapter and the lorebook travel alone."
            .to_string();
    }
    format!(
        "Sent with each request: {}, plus this chapter and the lorebook.",
        parts.join(" and ")
    )
}

/// How full this chapter's own conversation is and where it gets condensed,
/// so the memory hint above the messages has a number behind it.
pub(crate) fn conversation_line(used: usize, limit: usize) -> String {
    let fill = limit * crate::ai::CONTEXT_FILL_PERCENT / 100;
    format!(
        "This chapter's conversation: about {used} of {limit} tokens, condensed once it passes {fill} ({}%).",
        crate::ai::CONTEXT_FILL_PERCENT
    )
}

/// One short note under the endpoint field, or an empty string when the
/// connection speaks for itself. The old "home network needs no key" wording is
/// gone: the model list and the test say what works.
pub(crate) fn endpoint_note(settings: &AiSettings) -> String {
    let base = settings.base_url.trim();
    if base.is_empty() {
        return String::new();
    }
    if settings.is_demo() {
        return "This endpoint needs an API key.".to_string();
    }
    if crate::model::is_private_address(base) && base.starts_with("https://") {
        return "Plain HTTP will be used.".to_string();
    }
    String::new()
}

/// What the endpoint said about its context window, or a short "not reported".
pub(crate) fn context_line(limit: usize) -> String {
    if limit == 0 {
        "Context window not reported.".to_string()
    } else {
        format!("Context window: {limit} tokens.")
    }
}
