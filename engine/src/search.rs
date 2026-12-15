use crate::config::Post;
use crate::template::percent_encode_segment;

/// Generate a lightweight static JSON search index (`search.json`) for client-side ⌘K search.
pub fn render_search_index(posts: &[Post]) -> String {
    let mut out = String::from("[\n");
    for (i, post) in posts.iter().enumerate() {
        let url = format!("/blog/{}/", percent_encode_segment(&post.slug));
        let tags_json: Vec<String> = post
            .tags
            .iter()
            .map(|t| format!("\"{}\"", escape_json(t)))
            .collect();

        out.push_str(&format!(
            "  {{\"title\":\"{}\",\"url\":\"{}\",\"date\":\"{}\",\"description\":\"{}\",\"tags\":[{}]}}",
            escape_json(&post.title),
            escape_json(&url),
            escape_json(&post.date),
            escape_json(&post.description),
            tags_json.join(","),
        ));
        if i + 1 < posts.len() {
            out.push(',');
        }
        out.push('\n');
    }
    out.push_str("]\n");
    out
}

/// Same compiled article URLs and cover selection as the static blog.
pub fn render_media_index(posts: &[Post]) -> String {
    let mut result = Vec::new();
    for post in posts {
        if let Some(cover) = &post.cover_image {
            let slug = percent_encode_segment(&post.slug);
            result.push(format!(
                r#"{{"url":"/blog/{slug}/","cover":"{}"}}"#,
                escape_json(cover)
            ));
        }
    }
    format!("[{}]\n", result.join(","))
}

fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}
