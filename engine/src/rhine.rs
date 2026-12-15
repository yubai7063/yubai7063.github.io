use std::collections::BTreeMap;
use std::fmt::Write;

use crate::config::{Post, SiteConfig};
use crate::template::{escape_html, percent_encode_segment};

pub const STYLE: &str = include_str!("rhine/archive.css");
pub const SCRIPT: &str = include_str!("rhine/archive.js");
pub const SCENE: &str = include_str!("rhine/scene.js");

fn group_posts(posts: &[Post]) -> (BTreeMap<&str, Vec<(usize, &Post)>>, Vec<(usize, &Post)>) {
    let mut rows = BTreeMap::<&str, Vec<(usize, &Post)>>::new();
    let mut untagged = Vec::new();
    for (i, post) in posts.iter().enumerate() {
        if let Some(tag) = post
            .tags
            .iter()
            .map(|tag| tag.trim())
            .find(|tag| !tag.is_empty())
        {
            rows.entry(tag).or_default().push((i + 1, post));
        } else {
            untagged.push((i + 1, post));
        }
    }
    (rows, untagged)
}

pub fn render_index(cfg: &SiteConfig, posts: &[Post]) -> String {
    let (rows, untagged) = group_posts(posts);
    let count = rows.len() + usize::from(!untagged.is_empty());
    let mut rows: Vec<_> = rows.into_iter().collect();
    rows.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then(a.0.cmp(b.0)));
    let mut shelves = String::new();
    let mut filters = String::new();
    for (i, (name, records)) in rows
        .iter()
        .map(|(name, posts)| (*name, posts.as_slice()))
        .chain((!untagged.is_empty()).then_some(("未分类", untagged.as_slice())))
        .enumerate()
    {
        let name = escape_html(name);
        let n = i + 1;
        let _ = write!(filters, r##"<a href="#shelf-{n}">{name}</a>"##);
        let _ = write!(
            shelves,
            r#"
<section class="shelf" data-category="{name}" id="shelf-{n}" aria-labelledby="label-{n}">
  <header class="shelf-head">
    <h2 id="label-{n}">{name} <span>{} 篇</span></h2>
    <div class="controls" hidden>
      <span class="position" aria-hidden="true"></span>
      <button type="button" data-shift="-1" aria-label="{name}：上一槽" aria-controls="rail-{n}">‹</button>
      <button type="button" data-shift="1" aria-label="{name}：下一槽" aria-controls="rail-{n}">›</button>
    </div>
  </header>
  <ul class="rail" id="rail-{n}">
"#,
            records.len()
        );
        for (number, post) in records {
            let slug = percent_encode_segment(&post.slug);
            let title = escape_html(&post.title);
            let date = escape_html(&post.date);
            let _ = write!(
                shelves,
                r#"
    <li><a class="slot" href="/blog/{slug}/">
      <span class="case" aria-hidden="true"><span class="glass"><i></i><i></i></span><span class="index">CAT / {number:03}</span></span>
      <span class="record"><strong>{title}</strong><time datetime="{date}">{date}</time></span>
    </a></li>
"#
            );
        }
        shelves.push_str("  </ul>\n</section>\n");
    }
    if shelves.is_empty() {
        shelves.push_str("<p class=\"empty\">档案库里还没有公开文章。</p>");
    }
    let title = escape_html(&cfg.title);
    let description = escape_html(&cfg.description);
    format!(
        r##"<!doctype html>
<html lang="zh-CN"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="description" content="{description}">
<title>档案阵列 · {title}</title>
<link rel="alternate" type="application/rss+xml" title="RSS" href="/feed.xml">
<link rel="stylesheet" href="/rhine.css">
<script src="/rhine.js" defer></script>
<script src="/rhine-scene.js" defer></script></head>
<body>
<a class="skip" href="#archives">跳到档案</a>
<header class="mast"><a class="brand" href="/"><span class="brand-mark" aria-hidden="true"></span>{title}</a>
<nav aria-label="站点导航"><a href="/tags/">标签</a><a href="/feed.xml">RSS</a></nav></header>
<main id="archives">
<header class="intro">
  <div><h1>档案阵列</h1><p>按分类抽取笔记。左右滑动一行，打开任意档案。</p></div>
  <dl><div><dt>公开文章</dt><dd>{}</dd></div><div><dt>档案分类</dt><dd>{count}</dd></div></dl>
</header>
<section class="terminal" aria-label="实时三维档案终端" hidden>
  <div class="terminal-toolbar"><div class="terminal-title"><span class="signal-light" aria-hidden="true"></span>档案检索终端</div><button type="button" data-scene="replay">重播阵列</button></div>
  <div class="category-switch" role="group" aria-label="选择档案分类"></div>
  <div class="stage">
    <canvas tabindex="0" aria-label="三维档案阵列；方向键翻阅，Enter 阅读，Esc 归位"></canvas>
    <div class="stage-hint" aria-hidden="true">左右翻阅<span> / </span>点选抽取</div>
  </div>
  <div class="dock">
    <div class="selected" aria-live="polite"><span class="record-code"></span><strong class="scene-title"></strong></div>
    <div class="dock-controls">
      <button type="button" data-scene="previous" aria-label="上一份档案">←</button>
      <button type="button" data-scene="next" aria-label="下一份档案">→</button>
      <a class="scene-read" href="/blog/">阅读文章 ↗</a>
    </div>
  </div>
</section>
<details class="plain-index" open><summary>文字目录</summary>
<nav class="filters" aria-label="按分类跳转">{filters}</nav>
<div class="shelves">{shelves}</div>
</details>
</main>
<footer class="footer"><span>{title} / ARCHIVE INDEX</span><a href="/">返回首页</a></footer>
</body></html>
"##,
        posts.len()
    )
}
