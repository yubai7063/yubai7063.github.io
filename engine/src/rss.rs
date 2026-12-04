use crate::config::{Post, SiteConfig};
use crate::template::percent_encode_segment;

pub fn render_rss(cfg: &SiteConfig, posts: &[Post]) -> String {
    let mut items = String::new();
    for post in posts.iter().take(20) {
        let link = format!("{}/blog/{}/", cfg.base_url, percent_encode_segment(&post.slug));
        let pub_date = ymd_to_rfc2822(&post.date);
        items.push_str(&format!(
            r#"    <item>
      <title>{title}</title>
      <link>{link}</link>
      <guid isPermaLink="true">{link}</guid>
      <pubDate>{pub_date}</pubDate>
      <description>{desc}</description>
    </item>
"#,
            title = escape_xml(&post.title),
            link = escape_xml(&link),
            pub_date = pub_date,
            desc = escape_xml(&post.description),
        ));
    }

    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0" xmlns:atom="http://www.w3.org/2005/Atom">
  <channel>
    <title>{title}</title>
    <link>{base_url}/</link>
    <description>{description}</description>
    <language>zh-CN</language>
    <atom:link href="{base_url}/feed.xml" rel="self" type="application/rss+xml"/>
{items}  </channel>
</rss>
"#,
        title = escape_xml(&format!("{} {}", cfg.title, cfg.kaomoji)),
        base_url = escape_xml(&cfg.base_url),
        description = escape_xml(&cfg.description),
        items = items,
    )
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// Convert `YYYY-MM-DD` into an RFC-2822 date string (e.g. `Fri, 04 Dec 2026 00:00:00 +0800`).
fn ymd_to_rfc2822(date: &str) -> String {
    let parts: Vec<&str> = date.split('-').collect();
    if parts.len() != 3 {
        return "Thu, 01 Jan 1970 00:00:00 +0800".to_string();
    }
    let Ok(year) = parts[0].parse::<i32>() else {
        return "Thu, 01 Jan 1970 00:00:00 +0800".to_string();
    };
    let Ok(month) = parts[1].parse::<u32>() else {
        return "Thu, 01 Jan 1970 00:00:00 +0800".to_string();
    };
    let Ok(day) = parts[2].parse::<u32>() else {
        return "Thu, 01 Jan 1970 00:00:00 +0800".to_string();
    };

    let month_name = match month {
        1 => "Jan",
        2 => "Feb",
        3 => "Mar",
        4 => "Apr",
        5 => "May",
        6 => "Jun",
        7 => "Jul",
        8 => "Aug",
        9 => "Sep",
        10 => "Oct",
        11 => "Nov",
        12 => "Dec",
        _ => "Jan",
    };

    let dow = day_of_week(year, month, day);
    let dow_name = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"][dow];
    format!("{dow_name}, {day:02} {month_name} {year:04} 00:00:00 +0800")
}

/// Sakamoto's algorithm for day of week (0 = Sunday .. 6 = Saturday).
fn day_of_week(mut y: i32, m: u32, d: u32) -> usize {
    let t = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    if m < 3 {
        y -= 1;
    }
    let idx = (y + y / 4 - y / 100 + y / 400 + t[(m.clamp(1, 12) - 1) as usize] + d as i32)
        .rem_euclid(7);
    idx as usize
}
