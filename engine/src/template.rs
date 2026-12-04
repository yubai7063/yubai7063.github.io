use crate::config::{Page, Post, SiteConfig};
use crate::markdown::TocItem;

pub const STYLE_CSS: &str = include_str!("../assets/style.css");

const FAVICON_DATA_URI: &str = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 64 64'%3E%3Cpath fill='%23b86234' d='M12 28 L16 10 L27 20 Q32 18 37 20 L48 10 L52 28 Q56 36 52 46 Q46 56 32 56 Q18 56 12 46 Q8 36 12 28 Z'/%3E%3Ccircle cx='24' cy='36' r='3' fill='%23fff'/%3E%3Ccircle cx='40' cy='36' r='3' fill='%23fff'/%3E%3Cpath d='M29 43 Q32 46 35 43' stroke='%23fff' stroke-width='2.5' fill='none' stroke-linecap='round'/%3E%3C/svg%3E";

/// Minimalist line-art cat perched gracefully on the header divider line.
const DIVIDER_CAT_SVG: &str = r#"<svg id="divider-cat" class="divider-cat" viewBox="0 0 56 44" fill="none" xmlns="http://www.w3.org/2000/svg" role="img" aria-label="蹲在分割线上的极简小猫" title="点我呼噜一下 ฅ^•ﻌ•^ฅ">
  <!-- Tail hanging gently below the divider -->
  <path class="cat-tail" d="M40 30 C48 30 50 38 45 41 C42 43 39 40 41 38" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/>
  <!-- Sitting cat silhouette (masked with var(--bg) so it sits cleanly on the border line) -->
  <path d="M16 30 C14 23 16 17 19 14 L18 6 L25 11 C27 10.4 29 10.4 31 11 L38 6 L37 14 C40 17 42 23 40 30 Z" fill="var(--bg)" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round"/>
  <!-- Open eyes -->
  <g class="cat-eyes-open">
    <circle cx="24" cy="18" r="1.25" fill="currentColor"/>
    <circle cx="32" cy="18" r="1.25" fill="currentColor"/>
  </g>
  <!-- Happy squinting eyes on hover/click -->
  <g class="cat-eyes-happy" stroke="currentColor" stroke-width="1.4" stroke-linecap="round">
    <path d="M22.2 18.4 Q24 16.4 25.8 18.4"/>
    <path d="M30.2 18.4 Q32 16.4 33.8 18.4"/>
  </g>
  <!-- Tiny nose & whiskers -->
  <path d="M27 21 L28 22 L29 21" stroke="currentColor" stroke-width="1.2" stroke-linecap="round" stroke-linejoin="round"/>
  <path d="M13 19.5 L17.5 20 M13.5 22.5 L17.5 22 M38.5 20 L43 19.5 M38.5 22 L42.5 22.5" stroke="currentColor" stroke-width="1.1" stroke-linecap="round" opacity="0.7"/>
  <!-- Little paws resting on the divider -->
  <path d="M22 30 C22 32.2 25 32.2 25 30 M31 30 C31 32.2 34 32.2 34 30" fill="var(--bg)" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>
</svg>"#;

const THEME_INIT_SCRIPT: &str = r#"<script>
(function(){
  try {
    var t = localStorage.getItem('cat-blog-theme');
    if (t === 'dark' || t === 'light') {
      document.documentElement.setAttribute('data-theme', t);
    }
  } catch (e) {}
})();
</script>"#;

const GLOBAL_UI_SCRIPT: &str = r#"<script>
(function(){
  // 1. Theme toggle
  var btn = document.getElementById('theme-toggle');
  function currentTheme() {
    var attr = document.documentElement.getAttribute('data-theme');
    if (attr === 'dark' || attr === 'light') return attr;
    return window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light';
  }
  function syncIcon() {
    if (!btn) return;
    var isDark = currentTheme() === 'dark';
    btn.textContent = isDark ? '☀' : '☾';
    btn.setAttribute('aria-label', isDark ? '切换到浅色模式' : '切换到深色模式');
    btn.setAttribute('title', isDark ? '切换到浅色模式' : '切换到深色模式');
  }
  if (btn) {
    btn.addEventListener('click', function() {
      var next = currentTheme() === 'dark' ? 'light' : 'dark';
      document.documentElement.setAttribute('data-theme', next);
      try { localStorage.setItem('cat-blog-theme', next); } catch (e) {}
      syncIcon();
    });
    syncIcon();
  }

  // 2. Divider cat purr interaction
  var cat = document.getElementById('divider-cat');
  if (cat) {
    cat.addEventListener('click', function() {
      cat.classList.add('happy');
      setTimeout(function() { cat.classList.remove('happy'); }, 900);
    });
  }

  // 3. Static ⌘K Search Modal
  var overlay = document.getElementById('search-overlay');
  var input = document.getElementById('search-input');
  var resultsEl = document.getElementById('search-results');
  var openBtn = document.getElementById('search-open');
  var indexData = null;
  var selectedIdx = 0;

  function loadIndex(cb) {
    if (indexData) return cb(indexData);
    fetch('/search.json')
      .then(function(r) { return r.json(); })
      .then(function(d) { indexData = d; cb(d); })
      .catch(function() { cb([]); });
  }

  function renderResults(q) {
    loadIndex(function(items) {
      var kw = (q || '').trim().toLowerCase();
      var matched = items.filter(function(item) {
        if (!kw) return true;
        return item.title.toLowerCase().indexOf(kw) !== -1
          || item.description.toLowerCase().indexOf(kw) !== -1
          || item.tags.some(function(t) { return t.toLowerCase().indexOf(kw) !== -1; });
      });
      selectedIdx = 0;
      if (!matched.length) {
        resultsEl.innerHTML = '<div class="search-empty">ฅ(º ﾛ º ฅ) 没有找到相关文章</div>';
        return;
      }
      resultsEl.innerHTML = matched.map(function(item, idx) {
        var cls = idx === 0 ? 'search-item selected' : 'search-item';
        var tags = item.tags.length ? ' · #' + item.tags.join(' #') : '';
        return '<a class="' + cls + '" href="' + item.url + '">'
          + '<div class="search-item-head"><span class="search-item-title">' + escapeHtml(item.title) + '</span>'
          + '<span class="search-item-date">' + escapeHtml(item.date) + '</span></div>'
          + '<div class="search-item-desc">' + escapeHtml(item.description + tags) + '</div></a>';
      }).join('');
    });
  }

  function escapeHtml(s) {
    return s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
  }

  function openSearch() {
    if (!overlay) return;
    overlay.classList.add('open');
    overlay.setAttribute('aria-hidden', 'false');
    input.value = '';
    renderResults('');
    setTimeout(function() { input.focus(); }, 20);
  }

  function closeSearch() {
    if (!overlay) return;
    overlay.classList.remove('open');
    overlay.setAttribute('aria-hidden', 'true');
  }

  if (openBtn) openBtn.addEventListener('click', openSearch);
  if (overlay) {
    overlay.addEventListener('click', function(e) {
      if (e.target === overlay) closeSearch();
    });
  }
  if (input) {
    input.addEventListener('input', function() { renderResults(input.value); });
    input.addEventListener('keydown', function(e) {
      var links = resultsEl.querySelectorAll('.search-item');
      if (!links.length) return;
      if (e.key === 'ArrowDown') {
        e.preventDefault();
        selectedIdx = (selectedIdx + 1) % links.length;
      } else if (e.key === 'ArrowUp') {
        e.preventDefault();
        selectedIdx = (selectedIdx - 1 + links.length) % links.length;
      } else if (e.key === 'Enter') {
        e.preventDefault();
        links[selectedIdx].click();
        return;
      } else {
        return;
      }
      links.forEach(function(el, i) { el.classList.toggle('selected', i === selectedIdx); });
      links[selectedIdx].scrollIntoView({ block: 'nearest' });
    });
  }

  document.addEventListener('keydown', function(e) {
    if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') {
      e.preventDefault();
      if (overlay && overlay.classList.contains('open')) closeSearch(); else openSearch();
    } else if (e.key === 'Escape' && overlay && overlay.classList.contains('open')) {
      closeSearch();
    }
  });
})();
</script>"#;

const POST_ENHANCE_SCRIPT: &str = r#"<script>
(function(){
  // 1. Reading progress bar
  var bar = document.getElementById('reading-progress');
  if (bar) {
    function updateBar() {
      var doc = document.documentElement;
      var scrollTop = doc.scrollTop || document.body.scrollTop;
      var total = doc.scrollHeight - doc.clientHeight;
      var pct = total > 0 ? Math.min(100, (scrollTop / total) * 100) : 0;
      bar.style.width = pct.toFixed(1) + '%';
    }
    window.addEventListener('scroll', updateBar, { passive: true });
    updateBar();
  }

  // 2. Code block copy buttons
  document.querySelectorAll('.code-copy').forEach(function(btn) {
    btn.addEventListener('click', function() {
      var block = btn.closest('.code-block');
      var code = block ? block.querySelector('code') : null;
      if (!code) return;
      var text = code.textContent || '';
      if (navigator.clipboard && navigator.clipboard.writeText) {
        navigator.clipboard.writeText(text).then(function() {
          btn.textContent = '已复制 ✓';
          btn.classList.add('copied');
          setTimeout(function() {
            btn.textContent = '复制';
            btn.classList.remove('copied');
          }, 1600);
        });
      }
    });
  });

  // 3. Pet the Cat button
  var petBtn = document.getElementById('pet-btn');
  if (petBtn) {
    var key = 'cat-blog-pet:' + petBtn.getAttribute('data-slug');
    var label = petBtn.querySelector('.pet-label');
    var kaomoji = petBtn.querySelector('.pet-kaomoji');
    function render(petted) {
      petBtn.classList.toggle('petted', petted);
      petBtn.setAttribute('aria-pressed', petted ? 'true' : 'false');
      if (kaomoji) kaomoji.textContent = petted ? 'ฅ^≧ﻌ≦^ฅ' : 'ฅ^•ﻌ•^ฅ';
      if (label) label.textContent = petted ? '已摸猫 · 呼噜呼噜~' : '摸摸猫';
    }
    var initial = false;
    try { initial = localStorage.getItem(key) === '1'; } catch (e) {}
    render(initial);
    petBtn.addEventListener('click', function() {
      var next = !petBtn.classList.contains('petted');
      try { localStorage.setItem(key, next ? '1' : '0'); } catch (e) {}
      render(next);
    });
  }

  // 4. Floating left collapsible TOC + scroll spy
  var inlineToc = document.getElementById('inline-toc');
  var floatToc = document.getElementById('floating-toc');
  var floatToggle = document.getElementById('floating-toc-toggle');
  if (inlineToc && floatToc && floatToggle) {
    var narrowQuery = window.matchMedia('(max-width: 1180px)');
    var savedState = null;
    try { savedState = localStorage.getItem('cat-blog-float-toc'); } catch (e) {}

    function setCollapsed(collapsed, persist) {
      floatToc.classList.toggle('collapsed', collapsed);
      floatToggle.setAttribute('aria-expanded', collapsed ? 'false' : 'true');
      if (persist) {
        try { localStorage.setItem('cat-blog-float-toc', collapsed ? 'collapsed' : 'open'); } catch (e) {}
      }
    }

    if (narrowQuery.matches) {
      setCollapsed(true, false);
    } else if (savedState === 'collapsed') {
      setCollapsed(true, false);
    } else {
      setCollapsed(false, false);
    }

    floatToggle.addEventListener('click', function() {
      var next = !floatToc.classList.contains('collapsed');
      setCollapsed(next, !narrowQuery.matches);
    });

    // Show floating TOC once inline TOC scrolls above the viewport
    if ('IntersectionObserver' in window) {
      var io = new IntersectionObserver(function(entries) {
        entries.forEach(function(entry) {
          var scrolledPast = !entry.isIntersecting && entry.boundingClientRect.top < 0;
          floatToc.classList.toggle('visible', scrolledPast);
        });
      }, { threshold: 0 });
      io.observe(inlineToc);
    } else {
      window.addEventListener('scroll', function() {
        var rect = inlineToc.getBoundingClientRect();
        floatToc.classList.toggle('visible', rect.bottom < 0);
      }, { passive: true });
    }

    // Highlight active heading while scrolling
    var tocLinks = Array.prototype.slice.call(floatToc.querySelectorAll('.floating-toc-list a'));
    var headings = tocLinks.map(function(link) {
      var id = (link.getAttribute('href') || '').slice(1);
      return { link: link, el: document.getElementById(id) };
    }).filter(function(item) { return item.el; });

    function updateActiveHeading() {
      var current = headings[0];
      for (var i = 0; i < headings.length; i++) {
        if (headings[i].el.getBoundingClientRect().top <= 110) {
          current = headings[i];
        } else {
          break;
        }
      }
      tocLinks.forEach(function(l) { l.classList.remove('active'); });
      if (current) current.link.classList.add('active');
    }

    if (headings.length) {
      window.addEventListener('scroll', updateActiveHeading, { passive: true });
      updateActiveHeading();
    }

    // On narrow screens, collapse after jumping to a heading or clicking outside
    tocLinks.forEach(function(link) {
      link.addEventListener('click', function() {
        if (narrowQuery.matches) setCollapsed(true, false);
      });
    });
    document.addEventListener('click', function(e) {
      if (narrowQuery.matches && !floatToc.classList.contains('collapsed') && !floatToc.contains(e.target)) {
        setCollapsed(true, false);
      }
    });
  }
})();
</script>"#;

const TAG_FILTER_SCRIPT: &str = r#"<script>
(function(){
  var buttons = Array.prototype.slice.call(document.querySelectorAll('.tag-filter-btn'));
  var cards = Array.prototype.slice.call(document.querySelectorAll('#tag-post-list .post-card'));
  var statusText = document.getElementById('tag-status-text');
  var clearBtn = document.getElementById('tag-clear-btn');
  var emptyEl = document.getElementById('tag-empty');
  if (!buttons.length) return;

  var selected = new Set();

  function syncFromUrl() {
    try {
      var params = new URLSearchParams(window.location.search);
      var raw = params.get('tags') || params.get('tag') || '';
      raw.split(',').map(function(s){ return s.trim(); }).filter(Boolean).forEach(function(t){
        if (buttons.some(function(b){ return b.getAttribute('data-tag') === t; })) {
          selected.add(t);
        }
      });
    } catch (e) {}
  }

  function syncToUrl() {
    try {
      var url = new URL(window.location.href);
      if (selected.size > 0) {
        url.searchParams.set('tags', Array.from(selected).join(','));
        url.searchParams.delete('tag');
      } else {
        url.searchParams.delete('tags');
        url.searchParams.delete('tag');
      }
      window.history.replaceState(null, '', url.pathname + url.search);
    } catch (e) {}
  }

  function applyFilter() {
    var activeList = Array.from(selected);
    buttons.forEach(function(btn) {
      var t = btn.getAttribute('data-tag');
      var on = selected.has(t);
      btn.classList.toggle('active', on);
      btn.setAttribute('aria-pressed', on ? 'true' : 'false');
    });

    var visibleCount = 0;
    cards.forEach(function(card) {
      var cardTags = (card.getAttribute('data-tags') || '').split('\u001f').filter(Boolean);
      var matched = activeList.every(function(t) { return cardTags.indexOf(t) !== -1; });
      card.hidden = !matched;
      if (matched) visibleCount += 1;
    });

    if (emptyEl) emptyEl.hidden = visibleCount > 0;
    if (clearBtn) clearBtn.hidden = activeList.length === 0;
    if (statusText) {
      if (activeList.length === 0) {
        statusText.textContent = '全部文章 · 共 ' + visibleCount + ' 篇';
      } else {
        statusText.textContent = '已选 ' + activeList.map(function(t){ return '#' + t; }).join(' ') + ' · 匹配 ' + visibleCount + ' 篇';
      }
    }
  }

  buttons.forEach(function(btn) {
    btn.addEventListener('click', function() {
      var t = btn.getAttribute('data-tag');
      if (selected.has(t)) selected.delete(t); else selected.add(t);
      syncToUrl();
      applyFilter();
    });
  });

  if (clearBtn) {
    clearBtn.addEventListener('click', function() {
      selected.clear();
      syncToUrl();
      applyFilter();
    });
  }

  syncFromUrl();
  applyFilter();
})();
</script>"#;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ActiveNav {
    Home,
    Blog,
    Tags,
    Now,
    About,
    None,
}

fn render_layout(
    cfg: &SiteConfig,
    page_title: &str,
    description: &str,
    active: ActiveNav,
    main_html: &str,
    extra_top: &str,
    extra_script: &str,
) -> String {
    let full_title = if page_title.is_empty() || page_title == cfg.title {
        format!("{} {}", cfg.title, cfg.kaomoji)
    } else {
        format!("{} | {}", page_title, cfg.title)
    };

    let nav_link = |href: &str, label: &str, nav: ActiveNav| -> String {
        let cls = if active == nav { " class=\"active\"" } else { "" };
        format!("<a href=\"{href}\"{cls}>{label}</a>")
    };

    format!(
        r#"<!DOCTYPE html>
<html lang="zh-CN">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>{full_title}</title>
  <meta name="description" content="{desc}">
  <meta name="author" content="{author}">
  <link rel="icon" href="{favicon}">
  <link rel="alternate" type="application/rss+xml" title="{site_title} RSS" href="/feed.xml">
  <link rel="stylesheet" href="/style.css">
  {theme_init}
</head>
<body>
  {extra_top}
  <header>
    <div class="header-bar">
      <a class="site-brand" href="/">
        <span class="brand-title">{site_title}</span>
        <span class="brand-kaomoji" aria-hidden="true">{kaomoji}</span>
      </a>
      <div class="header-right">
        <nav aria-label="主导航">
          {nav_home}
          {nav_blog}
          {nav_tags}
          {nav_now}
          {nav_about}
        </nav>
        <div class="header-actions">
          <button id="search-open" class="icon-btn" type="button" aria-label="搜索文章" title="搜索文章 (⌘K)">
            <span>搜索</span><kbd>⌘K</kbd>
          </button>
          <button id="theme-toggle" class="icon-btn" type="button" aria-label="切换深浅色模式">☾</button>
        </div>
      </div>
    </div>
    {divider_cat}
  </header>
  <main>
{main_html}
  </main>
  <footer>
    <span>{kaomoji} {site_title} · 由 Rust 强力驱动</span>
    <span><a href="/feed.xml">RSS 订阅</a> · <a href="/blog/">全部文章</a></span>
  </footer>
  <div id="search-overlay" class="search-overlay" aria-hidden="true">
    <div class="search-dialog" role="dialog" aria-modal="true" aria-label="站内搜索">
      <div class="search-input-wrap">
        <input id="search-input" class="search-input" type="search" placeholder="搜索文章标题、摘要或标签…" autocomplete="off">
        <span class="search-esc">ESC</span>
      </div>
      <div id="search-results" class="search-results"></div>
    </div>
  </div>
  {global_ui}
  {extra_script}
</body>
</html>
"#,
        full_title = escape_html(&full_title),
        desc = escape_html(description),
        author = escape_html(&cfg.author),
        favicon = FAVICON_DATA_URI,
        site_title = escape_html(&cfg.title),
        kaomoji = escape_html(&cfg.kaomoji),
        theme_init = THEME_INIT_SCRIPT,
        extra_top = extra_top,
        nav_home = nav_link("/", "首页", ActiveNav::Home),
        nav_blog = nav_link("/blog/", "文章", ActiveNav::Blog),
        nav_tags = nav_link("/tags/", "标签", ActiveNav::Tags),
        nav_now = nav_link("/now/", "近况", ActiveNav::Now),
        nav_about = nav_link("/about/", "关于", ActiveNav::About),
        divider_cat = DIVIDER_CAT_SVG,
        main_html = main_html,
        global_ui = GLOBAL_UI_SCRIPT,
        extra_script = extra_script,
    )
}

fn render_post_cards(posts: &[&Post], list_id: Option<&str>) -> String {
    if posts.is_empty() {
        return "<p>还没有发布文章，去 <code>markdown/posts/</code> 写下第一篇吧 ฅ^•ﻌ•^ฅ</p>".to_string();
    }
    let id_attr = list_id
        .map(|id| format!(" id=\"{id}\""))
        .unwrap_or_default();
    let mut out = format!("<div{id_attr} class=\"post-list\">\n");
    for post in posts {
        let mut tags_html = String::new();
        for tag in &post.tags {
            tags_html.push_str(&format!(
                "<span class=\"mini-tag\">#{}</span>",
                escape_html(tag)
            ));
        }
        let data_tags = escape_html(&post.tags.join("\u{001f}"));

        out.push_str(&format!(
            r#"  <a class="post-card" href="/blog/{slug}/" data-tags="{data_tags}">
    <div class="post-card-top">
      <h3 class="post-card-title">{title}</h3>
      <time class="post-card-date" datetime="{date}">{date}</time>
    </div>
    <p class="post-card-desc">{desc}</p>
    <div class="post-card-foot">
      <div class="post-card-tags">{tags_html}</div>
      <span>约 {mins} 分钟阅读</span>
    </div>
  </a>
"#,
            slug = percent_encode_segment(&post.slug),
            data_tags = data_tags,
            title = escape_html(&post.title),
            date = escape_html(&post.date),
            desc = escape_html(&post.description),
            tags_html = tags_html,
            mins = post.reading_minutes,
        ));
    }
    out.push_str("</div>\n");
    out
}

fn render_tags_bar(all_tags: &[(String, usize)], active_tag: Option<&str>) -> String {
    if all_tags.is_empty() {
        return String::new();
    }
    let mut out = String::from("<div class=\"tags\" aria-label=\"标签筛选\">\n");
    for (tag, count) in all_tags {
        let is_active = active_tag == Some(tag.as_str());
        let cls = if is_active { "tag active" } else { "tag" };
        out.push_str(&format!(
            "  <a class=\"{cls}\" href=\"/tags/{href}/\">#{name} ({count})</a>\n",
            href = percent_encode_segment(tag),
            name = escape_html(tag),
        ));
    }
    out.push_str("</div>\n");
    out
}

fn render_toc(toc: &[TocItem]) -> String {
    if toc.len() < 2 {
        return String::new();
    }
    let mut out = String::from(
        "<details id=\"inline-toc\" class=\"toc\" open>\n  <summary>文章目录</summary>\n  <ul class=\"toc-list\">\n",
    );
    for item in toc {
        let cls = if item.level == 3 { " class=\"toc-h3\"" } else { "" };
        out.push_str(&format!(
            "    <li{cls}><a href=\"#{id}\">{text}</a></li>\n",
            id = escape_html(&item.id),
            text = escape_html(&item.text),
        ));
    }
    out.push_str("  </ul>\n</details>\n");
    out
}

fn render_floating_toc(toc: &[TocItem]) -> String {
    if toc.len() < 2 {
        return String::new();
    }
    let mut items = String::new();
    for item in toc {
        let cls = if item.level == 3 { " class=\"toc-h3\"" } else { "" };
        items.push_str(&format!(
            "      <li{cls}><a href=\"#{id}\" title=\"{text}\">{text}</a></li>\n",
            id = escape_html(&item.id),
            text = escape_html(&item.text),
        ));
    }
    format!(
        r#"<aside id="floating-toc" class="floating-toc" aria-label="悬浮文章目录">
  <button id="floating-toc-toggle" class="floating-toc-toggle" type="button" aria-expanded="true" aria-controls="floating-toc-body">
    <span>目录</span>
    <span class="floating-toc-chevron" aria-hidden="true">‹</span>
  </button>
  <nav id="floating-toc-body" class="floating-toc-body">
    <ul class="floating-toc-list">
{items}    </ul>
  </nav>
</aside>"#
    )
}

pub fn render_home(
    cfg: &SiteConfig,
    intro_html: &str,
    posts: &[Post],
    tag_count: usize,
) -> String {
    let recent: Vec<&Post> = posts.iter().take(cfg.recent_posts_limit).collect();
    let main_html = format!(
        r#"<section class="hero">
  {intro_html}
  <div class="hero-stats">
    <div class="hero-stats-group">
      <a href="/blog/">{post_count} 篇文章</a>
      <span class="hero-dot">·</span>
      <a href="/tags/">{tag_count} 个标签</a>
    </div>
    <a class="section-more" href="/feed.xml">RSS 订阅 ↗</a>
  </div>
</section>
<div class="section-header">
  <h2>最近文章</h2>
  <a class="section-more" href="/blog/">查看全部 →</a>
</div>
{cards}"#,
        intro_html = intro_html,
        post_count = posts.len(),
        tag_count = tag_count,
        cards = render_post_cards(&recent, None),
    );

    render_layout(
        cfg,
        &cfg.title,
        &cfg.description,
        ActiveNav::Home,
        &main_html,
        "",
        "",
    )
}

pub fn render_blog_index(
    cfg: &SiteConfig,
    posts: &[Post],
    all_tags: &[(String, usize)],
) -> String {
    let refs: Vec<&Post> = posts.iter().collect();
    let mut main_html = format!("<h1>文章</h1>\n<p class=\"post-meta\">共 {} 篇记录，按时间倒序排列。</p>\n", posts.len());
    main_html.push_str(&render_tags_bar(all_tags, None));
    main_html.push_str(&render_post_cards(&refs, None));

    render_layout(
        cfg,
        "文章",
        &format!("{} 的全部文章", cfg.title),
        ActiveNav::Blog,
        &main_html,
        "",
        "",
    )
}

pub fn render_tags_index(
    cfg: &SiteConfig,
    posts: &[Post],
    all_tags: &[(String, usize)],
) -> String {
    let refs: Vec<&Post> = posts.iter().collect();
    let mut buttons_html = String::from("<div class=\"tags\" role=\"group\" aria-label=\"多标签筛选\">\n");
    for (tag, count) in all_tags {
        buttons_html.push_str(&format!(
            "  <button type=\"button\" class=\"tag tag-filter-btn\" data-tag=\"{attr}\" aria-pressed=\"false\"><span>#{name}</span><span class=\"tag-count\">{count}</span></button>\n",
            attr = escape_html(tag),
            name = escape_html(tag),
            count = count,
        ));
    }
    buttons_html.push_str("</div>\n");

    let main_html = format!(
        r#"<h1>标签</h1>
<p class="post-meta">共 {tag_count} 个标签 · 点击可多选组合筛选文章。</p>
{buttons_html}
<div class="tag-filter-status">
  <span id="tag-status-text">全部文章 · 共 {post_count} 篇</span>
  <button id="tag-clear-btn" class="tag-clear-btn" type="button" hidden>清除筛选</button>
</div>
{cards}
<div id="tag-empty" class="tag-empty" hidden>ฅ(º ﾛ º ฅ) 没有同时包含这些标签的文章</div>"#,
        tag_count = all_tags.len(),
        buttons_html = buttons_html,
        post_count = posts.len(),
        cards = render_post_cards(&refs, Some("tag-post-list")),
    );

    render_layout(
        cfg,
        "标签",
        &format!("{} 的全部标签与筛选", cfg.title),
        ActiveNav::Tags,
        &main_html,
        "",
        TAG_FILTER_SCRIPT,
    )
}

pub fn render_tag_page(
    cfg: &SiteConfig,
    tag: &str,
    posts: &[&Post],
    all_tags: &[(String, usize)],
) -> String {
    let mut main_html = format!(
        "<h1>#{}</h1>\n<p><a class=\"back-link\" href=\"/tags/\">← 返回全部标签</a></p>\n",
        escape_html(tag)
    );
    main_html.push_str(&render_tags_bar(all_tags, Some(tag)));
    main_html.push_str(&render_post_cards(posts, None));

    render_layout(
        cfg,
        &format!("#{tag}"),
        &format!("标签 #{tag} 下的文章"),
        ActiveNav::Tags,
        &main_html,
        "",
        "",
    )
}

pub fn render_post_page(
    cfg: &SiteConfig,
    post: &Post,
    prev_post: Option<&Post>,
    next_post: Option<&Post>,
) -> String {
    let mut tags_html = String::new();
    if !post.tags.is_empty() {
        tags_html.push_str("<div class=\"tags\">");
        for tag in &post.tags {
            tags_html.push_str(&format!(
                "<a class=\"tag\" href=\"/tags/{href}/\">#{name}</a>",
                href = percent_encode_segment(tag),
                name = escape_html(tag),
            ));
        }
        tags_html.push_str("</div>");
    }

    let toc_html = render_toc(&post.toc);
    let floating_toc_html = render_floating_toc(&post.toc);

    let mut post_nav_html = String::new();
    if prev_post.is_some() || next_post.is_some() {
        post_nav_html.push_str("<nav class=\"post-nav\" aria-label=\"相邻文章\">\n");
        if let Some(prev) = prev_post {
            post_nav_html.push_str(&format!(
                "  <a class=\"nav-card prev\" href=\"/blog/{slug}/\">\n    <span class=\"nav-card-label\">← 上一篇</span>\n    <span class=\"nav-card-title\">{title}</span>\n  </a>\n",
                slug = percent_encode_segment(&prev.slug),
                title = escape_html(&prev.title),
            ));
        }
        if let Some(next) = next_post {
            post_nav_html.push_str(&format!(
                "  <a class=\"nav-card next\" href=\"/blog/{slug}/\">\n    <span class=\"nav-card-label\">下一篇 →</span>\n    <span class=\"nav-card-title\">{title}</span>\n  </a>\n",
                slug = percent_encode_segment(&next.slug),
                title = escape_html(&next.title),
            ));
        }
        post_nav_html.push_str("</nav>\n");
    }

    let main_html = format!(
        r#"<article>
  <div class="post-header">
    <h1>{title}</h1>
    <div class="post-meta">
      <time datetime="{date}">{date}</time>
      <span>·</span>
      <span>约 {mins} 分钟阅读</span>
    </div>
    {tags_html}
  </div>
  {toc_html}
  <div class="post-content">
{content}
  </div>
  <div class="pet-box">
    <button id="pet-btn" class="pet-btn" type="button" data-slug="{slug_attr}" aria-pressed="false">
      <span class="pet-kaomoji" aria-hidden="true">ฅ^•ﻌ•^ฅ</span>
      <span class="pet-label">摸摸猫</span>
    </button>
    <a class="back-link" href="/blog/">← 返回文章列表</a>
  </div>
  {post_nav_html}
</article>"#,
        title = escape_html(&post.title),
        date = escape_html(&post.date),
        mins = post.reading_minutes,
        tags_html = tags_html,
        toc_html = toc_html,
        content = post.html_content,
        slug_attr = escape_html(&post.slug),
        post_nav_html = post_nav_html,
    );

    let extra_top = format!(
        "<div id=\"reading-progress\" class=\"reading-progress\" aria-hidden=\"true\"></div>\n  {floating_toc_html}"
    );

    render_layout(
        cfg,
        &post.title,
        &post.description,
        ActiveNav::Blog,
        &main_html,
        &extra_top,
        POST_ENHANCE_SCRIPT,
    )
}

pub fn render_static_page(cfg: &SiteConfig, page: &Page, active: ActiveNav) -> String {
    let main_html = format!(
        "<article>\n  <div class=\"post-header\"><h1>{}</h1></div>\n{}\n</article>",
        escape_html(&page.title),
        page.html_content
    );
    render_layout(
        cfg,
        &page.title,
        &page.description,
        active,
        &main_html,
        "",
        POST_ENHANCE_SCRIPT,
    )
}

pub fn render_404(cfg: &SiteConfig) -> String {
    let main_html = r#"<div class="not-found">
  <div class="big-cat">ฅ(º ﾛ º ฅ)</div>
  <h1>404 — 这只猫走丢了</h1>
  <p>你访问的页面不存在，或者已经被猫猫藏起来了。</p>
  <p><a href="/">回到首页</a> · <a href="/blog/">看看文章</a></p>
</div>"#;

    render_layout(cfg, "404", "页面未找到", ActiveNav::None, main_html, "", "")
}

pub fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

pub fn percent_encode_segment(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}
