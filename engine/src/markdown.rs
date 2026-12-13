use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd, html};

#[derive(Debug, Clone)]
pub struct TocItem {
    pub level: u8,
    pub id: String,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct RenderedMarkdown {
    pub html: String,
    pub toc: Vec<TocItem>,
}

/// Render Markdown to HTML with GFM extensions, heading anchors, TOC extraction,
/// and styled code blocks (language badge + copy button).
pub fn render_markdown(markdown: &str) -> RenderedMarkdown {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_FOOTNOTES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);
    options.insert(Options::ENABLE_SMART_PUNCTUATION);
    options.insert(Options::ENABLE_HEADING_ATTRIBUTES);

    let raw_events: Vec<Event<'_>> = Parser::new_ext(markdown, options).collect();
    let mut out_events: Vec<Event<'_>> = Vec::with_capacity(raw_events.len() + 32);
    let mut toc: Vec<TocItem> = Vec::new();

    let mut i = 0;
    while i < raw_events.len() {
        match &raw_events[i] {
            Event::Start(Tag::Heading {
                level,
                id,
                classes,
                attrs,
            }) => {
                let mut j = i + 1;
                let mut heading_text = String::new();
                while j < raw_events.len() {
                    match &raw_events[j] {
                        Event::End(TagEnd::Heading(_)) => break,
                        Event::Text(t) | Event::Code(t) => heading_text.push_str(t),
                        _ => {}
                    }
                    j += 1;
                }

                let level_num = heading_level_num(*level);
                let slug = id
                    .as_ref()
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| heading_slug(&heading_text));

                if (2..=4).contains(&level_num) && !slug.is_empty() {
                    if level_num <= 3 {
                        toc.push(TocItem {
                            level: level_num,
                            id: slug.clone(),
                            text: heading_text.trim().to_string(),
                        });
                    }

                    let mut open_tag = format!("<h{level_num} id=\"{}\"", escape_attr(&slug));
                    if !classes.is_empty() {
                        let cls = classes
                            .iter()
                            .map(|c| c.as_ref())
                            .collect::<Vec<_>>()
                            .join(" ");
                        open_tag.push_str(&format!(" class=\"{}\"", escape_attr(&cls)));
                    }
                    for (k, v) in attrs {
                        if let Some(val) = v {
                            open_tag.push_str(&format!(" {k}=\"{}\"", escape_attr(val)));
                        } else {
                            open_tag.push_str(&format!(" {k}"));
                        }
                    }
                    open_tag.push('>');
                    out_events.push(Event::Html(open_tag.into()));

                    for ev in &raw_events[i + 1..j] {
                        out_events.push(ev.clone());
                    }

                    let anchor = format!(
                        "<a class=\"heading-anchor\" href=\"#{}\" aria-label=\"链接到此标题\">#</a></h{level_num}>",
                        escape_attr(&slug)
                    );
                    out_events.push(Event::Html(anchor.into()));

                    i = j + 1;
                    continue;
                }
            }
            Event::Start(Tag::CodeBlock(kind)) => {
                let lang = match kind {
                    CodeBlockKind::Fenced(info) => info
                        .split_whitespace()
                        .next()
                        .unwrap_or("")
                        .trim()
                        .to_string(),
                    CodeBlockKind::Indented => String::new(),
                };

                let mut j = i + 1;
                let mut code_text = String::new();
                while j < raw_events.len() {
                    match &raw_events[j] {
                        Event::End(TagEnd::CodeBlock) => break,
                        Event::Text(t) => code_text.push_str(t),
                        _ => {}
                    }
                    j += 1;
                }

                let display_lang = if lang.is_empty() { "text" } else { lang.as_str() };
                let lang_class = if lang.is_empty() {
                    String::new()
                } else {
                    format!(" class=\"language-{}\"", escape_attr(&lang))
                };

                let block_html = format!(
                    "<div class=\"code-block\">\
<div class=\"code-header\">\
<span class=\"code-lang\">{}</span>\
<button type=\"button\" class=\"code-copy\" aria-label=\"复制代码\">复制</button>\
</div>\
<pre><code{lang_class}>{}</code></pre>\
</div>",
                    escape_html(display_lang),
                    escape_html(&code_text),
                );
                out_events.push(Event::Html(block_html.into()));

                i = j + 1;
                continue;
            }
            _ => {}
        }

        out_events.push(raw_events[i].clone());
        i += 1;
    }

    let mut html_output = String::new();
    html::push_html(&mut html_output, out_events.into_iter());
    RenderedMarkdown {
        html: html_output,
        toc,
    }
}

/// Estimate reading time in minutes for mixed Chinese (CJK) and Latin text.
pub fn estimate_reading_minutes(markdown: &str) -> usize {
    let mut cjk_chars = 0usize;
    let mut latin_words = 0usize;
    let mut in_latin_word = false;

    for ch in markdown.chars() {
        if is_cjk(ch) {
            cjk_chars += 1;
            in_latin_word = false;
        } else if ch.is_alphanumeric() {
            if !in_latin_word {
                latin_words += 1;
                in_latin_word = true;
            }
        } else {
            in_latin_word = false;
        }
    }

    let minutes = (cjk_chars as f64 / 300.0) + (latin_words as f64 / 200.0);
    minutes.ceil().max(1.0) as usize
}

/// Extract a plain-text excerpt if no description is provided in frontmatter.
pub fn extract_excerpt(markdown: &str, max_chars: usize) -> String {
    let mut plain = String::new();
    for event in Parser::new(markdown) {
        if let Event::Text(t) | Event::Code(t) = event {
            if !plain.is_empty() && !plain.ends_with(' ') {
                plain.push(' ');
            }
            plain.push_str(&t);
            if plain.chars().count() >= max_chars {
                break;
            }
        }
    }
    let trimmed: String = plain.chars().take(max_chars).collect();
    if plain.chars().count() > max_chars {
        format!("{}…", trimmed.trim())
    } else {
        trimmed.trim().to_string()
    }
}

/// Extract the first Markdown image URL from the document body, if any.
pub fn extract_first_image(markdown: &str) -> Option<String> {
    for event in Parser::new(markdown) {
        if let Event::Start(Tag::Image { dest_url, .. }) = event {
            let url = dest_url.trim();
            if !url.is_empty() {
                return Some(url.to_string());
            }
        }
    }
    None
}

fn heading_level_num(level: HeadingLevel) -> u8 {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

fn heading_slug(text: &str) -> String {
    let mut out = String::new();
    let mut last_dash = false;
    for ch in text.trim().chars() {
        if ch.is_alphanumeric() || is_cjk(ch) {
            for lc in ch.to_lowercase() {
                out.push(lc);
            }
            last_dash = false;
        } else if (ch.is_whitespace() || ch == '-' || ch == '_') && !last_dash && !out.is_empty() {
            out.push('-');
            last_dash = true;
        }
    }
    out.trim_end_matches('-').to_string()
}

fn is_cjk(ch: char) -> bool {
    matches!(
        ch as u32,
        0x4E00..=0x9FFF | 0x3400..=0x4DBF | 0xF900..=0xFAFF | 0x3040..=0x30FF | 0xAC00..=0xD7AF
    )
}

fn escape_attr(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
