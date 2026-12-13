use std::fs;
use std::path::Path;

use crate::markdown::TocItem;

#[derive(Debug, Clone)]
pub struct SiteConfig {
    pub title: String,
    pub kaomoji: String,
    pub description: String,
    pub author: String,
    pub avatar: Option<String>,
    pub base_url: String,
    pub recent_posts_limit: usize,
}

impl Default for SiteConfig {
    fn default() -> Self {
        Self {
            title: "Cat Blog".to_string(),
            kaomoji: "ฅ^•ﻌ•^ฅ".to_string(),
            description: "一只极简猫咪的个人博客".to_string(),
            author: "yubai7063".to_string(),
            avatar: None,
            base_url: "https://yubai7063.github.io".to_string(),
            recent_posts_limit: 5,
        }
    }
}

impl SiteConfig {
    pub fn load(path: &Path) -> Self {
        let mut cfg = Self::default();
        let Ok(content) = fs::read_to_string(path) else {
            return cfg;
        };

        for raw_line in content.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((key, val)) = line.split_once('=') else {
                continue;
            };
            let key = key.trim();
            let val = unquote(val.trim());

            match key {
                "title" => cfg.title = val,
                "kaomoji" => cfg.kaomoji = val,
                "description" => cfg.description = val,
                "author" => cfg.author = val,
                "avatar" => {
                    if !val.is_empty() {
                        cfg.avatar = Some(val);
                    }
                }
                "base_url" => cfg.base_url = val.trim_end_matches('/').to_string(),
                "recent_posts_limit" => {
                    if let Ok(n) = val.parse::<usize>() {
                        cfg.recent_posts_limit = n;
                    }
                }
                _ => {}
            }
        }
        cfg
    }
}

#[derive(Debug, Clone, Default)]
pub struct Frontmatter {
    pub title: String,
    pub date: String,
    pub slug: Option<String>,
    pub description: Option<String>,
    pub tags: Vec<String>,
    pub draft: bool,
    pub pinned: bool,
    pub cover: Option<String>,
    pub cover_ratio: Option<String>,
    pub cover_color: Option<String>,
    pub cover_quote: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Post {
    pub title: String,
    pub date: String,
    pub slug: String,
    pub description: String,
    pub tags: Vec<String>,
    pub pinned: bool,
    pub reading_minutes: usize,
    pub html_content: String,
    pub toc: Vec<TocItem>,
    pub cover_image: Option<String>,
    pub cover_ratio: String,
    pub cover_theme: String,
    #[allow(dead_code)]
    pub cover_quote: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Page {
    pub title: String,
    pub description: String,
    pub html_content: String,
}

/// Split a Markdown document into optional YAML-style frontmatter (`--- ... ---`) and body.
pub fn parse_frontmatter(input: &str) -> (Frontmatter, &str) {
    let normalized = input.strip_prefix('\u{feff}').unwrap_or(input);
    let Some(rest) = normalized
        .strip_prefix("---\n")
        .or_else(|| normalized.strip_prefix("---\r\n"))
    else {
        return (Frontmatter::default(), normalized);
    };

    let mut fm = Frontmatter::default();
    let mut body_start = None;
    let mut offset = 0;

    for line in rest.split_inclusive('\n') {
        let trimmed = line.trim();
        offset += line.len();
        if trimmed == "---" {
            body_start = Some(offset);
            break;
        }
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some((key, val)) = trimmed.split_once(':') else {
            continue;
        };
        let key = key.trim();
        let val = val.trim();

        match key {
            "title" => fm.title = unquote(val),
            "date" => fm.date = unquote(val),
            "slug" => {
                let s = unquote(val);
                if !s.is_empty() {
                    fm.slug = Some(s);
                }
            }
            "description" | "summary" => {
                let s = unquote(val);
                if !s.is_empty() {
                    fm.description = Some(s);
                }
            }
            "tags" => {
                fm.tags = parse_tags(val);
            }
            "draft" => {
                fm.draft = matches!(val.to_ascii_lowercase().as_str(), "true" | "yes" | "1");
            }
            "pinned" | "pin" | "top" => {
                fm.pinned = matches!(val.to_ascii_lowercase().as_str(), "true" | "yes" | "1");
            }
            "cover" | "image" => {
                let s = unquote(val);
                if !s.is_empty() {
                    fm.cover = Some(s);
                }
            }
            "cover_ratio" | "ratio" => {
                let s = unquote(val);
                if !s.is_empty() {
                    fm.cover_ratio = Some(s);
                }
            }
            "cover_color" | "color" => {
                let s = unquote(val);
                if !s.is_empty() {
                    fm.cover_color = Some(s);
                }
            }
            "cover_quote" | "quote" => {
                let s = unquote(val);
                if !s.is_empty() {
                    fm.cover_quote = Some(s);
                }
            }
            _ => {}
        }
    }

    match body_start {
        Some(idx) => (fm, &rest[idx..]),
        None => (Frontmatter::default(), normalized),
    }
}

/// Derive a clean URL slug from a filename like `2026-12-04-hello-cat-blog.md` -> `hello-cat-blog`.
pub fn slug_from_filename(stem: &str) -> String {
    let bytes = stem.as_bytes();
    if bytes.len() > 11
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes[10] == b'-'
        && bytes[..4].iter().all(|b| b.is_ascii_digit())
        && bytes[5..7].iter().all(|b| b.is_ascii_digit())
        && bytes[8..10].iter().all(|b| b.is_ascii_digit())
    {
        return stem[11..].to_string();
    }
    stem.to_string()
}

/// Derive a date `YYYY-MM-DD` from a filename prefix if frontmatter omitted `date`.
pub fn date_from_filename(stem: &str) -> Option<String> {
    let bytes = stem.as_bytes();
    if bytes.len() >= 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes[..4].iter().all(|b| b.is_ascii_digit())
        && bytes[5..7].iter().all(|b| b.is_ascii_digit())
        && bytes[8..10].iter().all(|b| b.is_ascii_digit())
    {
        return Some(stem[..10].to_string());
    }
    None
}

fn unquote(s: &str) -> String {
    let s = s.trim();
    if (s.starts_with('"') && s.ends_with('"') && s.len() >= 2)
        || (s.starts_with('\'') && s.ends_with('\'') && s.len() >= 2)
    {
        s[1..s.len() - 1].to_string()
    } else {
        s.to_string()
    }
}

fn parse_tags(raw: &str) -> Vec<String> {
    let trimmed = raw.trim().trim_start_matches('[').trim_end_matches(']');
    trimmed
        .split(',')
        .map(unquote)
        .filter(|t| !t.is_empty())
        .collect()
}

/// Deterministically pick one of the editorial pastel cover palettes for text-only posts.
pub fn pick_cover_theme(slug: &str, custom: Option<&str>) -> String {
    const PALETTES: &[&str] = &["rose", "apricot", "sage", "sky", "lavender", "sand"];
    if let Some(c) = custom {
        let lower = c.trim().to_ascii_lowercase();
        if PALETTES.contains(&lower.as_str()) {
            return lower;
        }
    }
    let hash = stable_hash(slug);
    PALETTES[hash % PALETTES.len()].to_string()
}

/// Deterministically pick a natural Xiaohongshu-style card aspect ratio so the waterfall varies organically.
pub fn pick_cover_ratio(slug: &str, has_image: bool, custom: Option<&str>) -> String {
    if let Some(r) = custom {
        let cleaned = r.trim().replace(':', "/");
        if matches!(cleaned.as_str(), "3/4" | "4/5" | "5/6" | "1/1" | "4/3" | "16/10") {
            return cleaned;
        }
    }
    if has_image {
        return "auto".to_string();
    }
    const TEXT_RATIOS: &[&str] = &["3/4", "4/5", "1/1", "4/3", "5/6"];
    let hash = stable_hash(slug).wrapping_mul(31);
    TEXT_RATIOS[hash % TEXT_RATIOS.len()].to_string()
}

fn stable_hash(s: &str) -> usize {
    let mut h: usize = 5381;
    for b in s.bytes() {
        h = h.wrapping_mul(33).wrapping_add(b as usize);
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_frontmatter() {
        let doc = "---\ntitle: \"你好 Cat Blog\"\ndate: 2026-12-04\ntags: [随笔, Rust]\ncover: /assets/cat.jpg\ncover_ratio: 3/4\ncover_color: rose\ncover_quote: 慢慢写字\n---\n\n正文内容";
        let (fm, body) = parse_frontmatter(doc);
        assert_eq!(fm.title, "你好 Cat Blog");
        assert_eq!(fm.date, "2026-12-04");
        assert_eq!(fm.tags, vec!["随笔", "Rust"]);
        assert_eq!(fm.cover.as_deref(), Some("/assets/cat.jpg"));
        assert_eq!(fm.cover_ratio.as_deref(), Some("3/4"));
        assert_eq!(fm.cover_color.as_deref(), Some("rose"));
        assert_eq!(fm.cover_quote.as_deref(), Some("慢慢写字"));
        assert!(!fm.draft);
        assert_eq!(body.trim(), "正文内容");
    }

    #[test]
    fn test_cover_defaults() {
        assert_eq!(pick_cover_theme("demo", Some("sage")), "sage");
        assert_eq!(pick_cover_ratio("demo", false, Some("3:4")), "3/4");
        assert_eq!(pick_cover_ratio("demo", true, None), "auto");
    }

    #[test]
    fn test_slug_and_date_from_filename() {
        assert_eq!(slug_from_filename("2026-12-04-hello-cat"), "hello-cat");
        assert_eq!(
            date_from_filename("2026-12-04-hello-cat").as_deref(),
            Some("2026-12-04")
        );
        assert_eq!(slug_from_filename("custom-post"), "custom-post");
    }
}
