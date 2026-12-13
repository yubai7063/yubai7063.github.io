use crate::config::{Page, Post, SiteConfig};
use crate::markdown::TocItem;

pub const STYLE_CSS: &str = include_str!("../assets/style.css");

const FAVICON_DATA_URI: &str = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 64 64'%3E%3Crect width='64' height='64' rx='18' fill='%23ff2442'/%3E%3Cpath fill='%23ffffff' d='M16 30 L19 16 L28 24 Q32 22.5 36 24 L45 16 L48 30 Q51 37 47 45 Q42 52 32 52 Q22 52 17 45 Q13 37 16 30 Z'/%3E%3Ccircle cx='26' cy='36' r='2.5' fill='%23ff2442'/%3E%3Ccircle cx='38' cy='36' r='2.5' fill='%23ff2442'/%3E%3Cpath d='M29.5 41.5 Q32 44 34.5 41.5' stroke='%23ff2442' stroke-width='2.2' fill='none' stroke-linecap='round'/%3E%3C/svg%3E";

const CAT_AVATAR_SVG: &str = r#"<svg viewBox="0 0 32 32" fill="none" xmlns="http://www.w3.org/2000/svg" aria-hidden="true">
  <rect width="32" height="32" rx="16" fill="var(--primary-soft)"/>
  <path d="M8.5 15.5 L10 9.5 L14 13 Q16 12.4 18 13 L22 9.5 L23.5 15.5 Q25 19 23 22.5 Q20.5 25.5 16 25.5 Q11.5 25.5 9 22.5 Q7 19 8.5 15.5 Z" fill="var(--surface)" stroke="var(--primary)" stroke-width="1.4" stroke-linejoin="round"/>
  <circle cx="13.2" cy="18" r="1.15" fill="var(--heading)"/>
  <circle cx="18.8" cy="18" r="1.15" fill="var(--heading)"/>
  <path d="M14.7 20.8 Q16 22 17.3 20.8" stroke="var(--primary)" stroke-width="1.3" stroke-linecap="round"/>
</svg>"#;

const BANNER_CAT_SVG: &str = r#"<svg id="banner-cat" class="banner-cat" viewBox="0 0 56 44" fill="none" xmlns="http://www.w3.org/2000/svg" role="img" aria-label="蹲在分割线上的极简小猫" title="点我呼噜一下 ฅ^•ﻌ•^ฅ">
  <path class="cat-tail" d="M40 30 C48 30 50 38 45 41 C42 43 39 40 41 38" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/>
  <path d="M16 30 C14 23 16 17 19 14 L18 6 L25 11 C27 10.4 29 10.4 31 11 L38 6 L37 14 C40 17 42 23 40 30 Z" fill="var(--surface-soft)" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round"/>
  <g class="cat-eyes-open">
    <circle cx="24" cy="18" r="1.25" fill="currentColor"/>
    <circle cx="32" cy="18" r="1.25" fill="currentColor"/>
  </g>
  <g class="cat-eyes-happy" stroke="currentColor" stroke-width="1.4" stroke-linecap="round">
    <path d="M22.2 18.4 Q24 16.4 25.8 18.4"/>
    <path d="M30.2 18.4 Q32 16.4 33.8 18.4"/>
  </g>
  <path d="M27 21 L28 22 L29 21" stroke="currentColor" stroke-width="1.2" stroke-linecap="round" stroke-linejoin="round"/>
  <path d="M13 19.5 L17.5 20 M13.5 22.5 L17.5 22 M38.5 20 L43 19.5 M38.5 22 L42.5 22.5" stroke="currentColor" stroke-width="1.1" stroke-linecap="round" opacity="0.7"/>
  <path d="M22 30 C22 32.2 25 32.2 25 30 M31 30 C31 32.2 34 32.2 34 30" fill="var(--surface-soft)" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>
</svg>"#;

const BANNER_MONKEY_SVG: &str = r#"<svg id="banner-monkey" class="banner-monkey" viewBox="0 0 52 52" fill="none" xmlns="http://www.w3.org/2000/svg" role="img" aria-label="挂在虚线上的极简小猴子" title="点我荡一下秋千 (•̀ᴗ•́)و">
  <g class="monkey-swing">
    <path class="monkey-tail" d="M32 37 C40.5 37 44 43 39.8 46 C36.8 48 33.8 45.5 35.8 43.2" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/>
    <path d="M19.5 19.5 C16.5 13.5 19 7.5 24.4 6.2 M32.5 19.5 C34.8 14.8 32.5 11 27.6 10.2" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/>
    <circle cx="15.4" cy="25" r="3.7" fill="var(--surface-soft)" stroke="currentColor" stroke-width="1.6"/>
    <path d="M14.7 23.8 C13.7 24.5 13.7 25.7 14.8 26.2" stroke="currentColor" stroke-width="1.1" stroke-linecap="round" opacity="0.7"/>
    <circle cx="36.6" cy="25" r="3.7" fill="var(--surface-soft)" stroke="currentColor" stroke-width="1.6"/>
    <path d="M37.3 23.8 C38.3 24.5 38.3 25.7 37.2 26.2" stroke="currentColor" stroke-width="1.1" stroke-linecap="round" opacity="0.7"/>
    <path d="M20 31.8 C18.8 36.2 20.2 41 26 41 C31.8 41 33.2 36.2 32 31.8 Z" fill="var(--surface-soft)" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round"/>
    <path d="M21.8 40.8 C21.8 43.2 24.4 43.2 24.4 40.8 M27.6 40.8 C27.6 43.2 30.2 43.2 30.2 40.8" fill="var(--surface-soft)" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>
    <ellipse cx="26" cy="25" rx="9.5" ry="8.2" fill="var(--surface-soft)" stroke="currentColor" stroke-width="1.6"/>
    <path d="M25.5 16.8 C25.2 14.4 27.2 13.8 27.6 15.6" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"/>
    <path d="M18.4 23.5 C19.8 20 23.5 20 26 21.8 C28.5 20 32.2 20 33.6 23.5" stroke="currentColor" stroke-width="1.1" stroke-linecap="round" stroke-linejoin="round" opacity="0.5"/>
    <g class="monkey-eyes-open">
      <circle cx="22.5" cy="25.2" r="1.25" fill="currentColor"/>
      <circle cx="29.5" cy="25.2" r="1.25" fill="currentColor"/>
    </g>
    <g class="monkey-eyes-happy" stroke="currentColor" stroke-width="1.4" stroke-linecap="round">
      <path d="M20.8 25.6 Q22.5 23.6 24.2 25.6"/>
      <path d="M27.8 25.6 Q29.5 23.6 31.2 25.6"/>
    </g>
    <path d="M24.2 28.8 Q26 30.4 27.8 28.8" stroke="currentColor" stroke-width="1.2" stroke-linecap="round"/>
    <circle cx="24.4" cy="6.2" r="2.1" fill="var(--surface-soft)" stroke="currentColor" stroke-width="1.5"/>
    <circle cx="27.6" cy="10.2" r="2.1" fill="var(--surface-soft)" stroke="currentColor" stroke-width="1.5"/>
  </g>
</svg>"#;

const HEART_ICON_SVG: &str = r#"<svg class="heart-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20.84 4.61a5.5 5.5 0 0 0-7.78 0L12 5.67l-1.06-1.06a5.5 5.5 0 0 0-7.78 7.78l1.06 1.06L12 21.23l7.78-7.78 1.06-1.06a5.5 5.5 0 0 0 0-7.78z"/></svg>"#;

const SEARCH_ICON_SVG: &str = r#"<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/></svg>"#;

const ICON_DISCOVER: &str = r#"<svg width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="10"/><polygon points="16.24 7.76 14.12 14.12 7.76 16.24 9.88 9.88 16.24 7.76"/></svg>"#;
const ICON_NOTES: &str = r#"<svg width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="3" y="3" width="7" height="9" rx="2"/><rect x="14" y="3" width="7" height="5" rx="2"/><rect x="14" y="12" width="7" height="9" rx="2"/><rect x="3" y="16" width="7" height="5" rx="2"/></svg>"#;
const ICON_TAGS: &str = r#"<svg width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><line x1="4" y1="9" x2="20" y2="9"/><line x1="4" y1="15" x2="20" y2="15"/><line x1="10" y1="3" x2="8" y2="21"/><line x1="16" y1="3" x2="14" y2="21"/></svg>"#;
const ICON_NOW: &str = r#"<svg width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="10"/><polyline points="12 6 12 12 16 14"/></svg>"#;
const ICON_ABOUT: &str = r#"<svg width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="8" r="4"/><path d="M5 20a7 7 0 0 1 14 0"/></svg>"#;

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

  // 2. Banner cat & monkey interactions
  ['banner-cat', 'banner-monkey'].forEach(function(id) {
    var el = document.getElementById(id);
    if (el) {
      el.addEventListener('click', function() {
        el.classList.add('happy');
        setTimeout(function() { el.classList.remove('happy'); }, 900);
      });
    }
  });

  // 3. Note card heart/like buttons (synced with post-page pet-btn)
  document.querySelectorAll('.like-btn').forEach(function(likeBtn) {
    var slug = likeBtn.getAttribute('data-slug');
    if (!slug) return;
    var key = 'cat-blog-pet:' + slug;
    var label = likeBtn.querySelector('.like-label');
    function syncLike(liked) {
      likeBtn.classList.toggle('liked', liked);
      likeBtn.setAttribute('aria-pressed', liked ? 'true' : 'false');
      if (label) label.textContent = liked ? '已喜欢' : '喜欢';
    }
    var initial = false;
    try { initial = localStorage.getItem(key) === '1'; } catch (e) {}
    syncLike(initial);
    likeBtn.addEventListener('click', function(e) {
      e.preventDefault();
      e.stopPropagation();
      var next = !likeBtn.classList.contains('liked');
      try { localStorage.setItem(key, next ? '1' : '0'); } catch (err) {}
      syncLike(next);
    });
  });

  // 4. Static ⌘K Search Modal
  var overlay = document.getElementById('search-overlay');
  var input = document.getElementById('search-input');
  var resultsEl = document.getElementById('search-results');
  var openBtns = document.querySelectorAll('[data-search-open]');
  var indexData = null;
  var selectedIdx = 0;

  function loadIndex(cb) {
    if (indexData) return cb(indexData);
    fetch('/search.json')
      .then(function(r) { return r.json(); })
      .then(function(d) { indexData = d; cb(d); })
      .catch(function() { cb([]); });
  }

  function escapeHtml(s) {
    return s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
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
        resultsEl.innerHTML = '<div class="search-empty">ฅ(º ﾛ º ฅ) 没有找到相关笔记</div>';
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

  openBtns.forEach(function(el) { el.addEventListener('click', openSearch); });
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

const WATERFALL_SCRIPT: &str = r#"<script>
(function(){
  // Progressive shortest-column masonry layout (preserves left-to-right recency order)
  function getColCount(width) {
    if (width >= 1160) return 4;
    if (width >= 820) return 3;
    if (width >= 300) return 2;
    return 1;
  }

  function layoutFeed(feed) {
    if (!feed) return;
    var cards = feed._allCards;
    if (!cards) {
      cards = Array.prototype.slice.call(feed.querySelectorAll(':scope > .note-card'));
      feed._allCards = cards;
    }
    var visibleCards = cards.filter(function(c) { return !c.hidden; });
    var colCount = getColCount(feed.clientWidth || window.innerWidth);

    feed.innerHTML = '';
    if (!visibleCards.length) return;

    var cols = [];
    var heights = [];
    for (var i = 0; i < colCount; i++) {
      var col = document.createElement('div');
      col.className = 'waterfall-col';
      feed.appendChild(col);
      cols.push(col);
      heights.push(0);
    }

    visibleCards.forEach(function(card) {
      var minIdx = 0;
      for (var c = 1; c < colCount; c++) {
        if (heights[c] < heights[minIdx]) minIdx = c;
      }
      cols[minIdx].appendChild(card);
      heights[minIdx] += card.offsetHeight || 320;
    });
    feed.classList.add('masonry-ready');
  }

  var feeds = Array.prototype.slice.call(document.querySelectorAll('.waterfall-feed'));
  window.__relayoutWaterfalls = function() {
    feeds.forEach(layoutFeed);
  };

  if (feeds.length) {
    window.__relayoutWaterfalls();
    var resizeTimer = null;
    window.addEventListener('resize', function() {
      clearTimeout(resizeTimer);
      resizeTimer = setTimeout(window.__relayoutWaterfalls, 120);
    });
    feeds.forEach(function(feed) {
      feed.querySelectorAll('img').forEach(function(img) {
        if (!img.complete) {
          img.addEventListener('load', window.__relayoutWaterfalls, { once: true });
        }
      });
    });
  }

  // Channel strip instant single-tag filtering (for Home & Blog pages)
  var channelStrip = document.querySelector('[data-channel-filter]');
  if (channelStrip) {
    var feedId = channelStrip.getAttribute('data-channel-filter');
    var targetFeed = document.getElementById(feedId);
    var emptyHint = document.getElementById('channel-empty');
    var pills = Array.prototype.slice.call(channelStrip.querySelectorAll('.channel-pill'));
    if (targetFeed && pills.length) {
      var allCards = targetFeed._allCards || Array.prototype.slice.call(targetFeed.querySelectorAll('.note-card'));
      targetFeed._allCards = allCards;

      function applyChannel(tag) {
        pills.forEach(function(p) {
          var active = (p.getAttribute('data-channel') || '') === tag;
          p.classList.toggle('active', active);
          p.setAttribute('aria-pressed', active ? 'true' : 'false');
        });
        var visible = 0;
        allCards.forEach(function(card) {
          if (!tag) {
            card.hidden = false;
            visible += 1;
          } else {
            var cardTags = (card.getAttribute('data-tags') || '').split('\u001f').filter(Boolean);
            var ok = cardTags.indexOf(tag) !== -1;
            card.hidden = !ok;
            if (ok) visible += 1;
          }
        });
        if (emptyHint) emptyHint.hidden = visible > 0;
        layoutFeed(targetFeed);
      }

      pills.forEach(function(pill) {
        pill.addEventListener('click', function() {
          var tag = pill.getAttribute('data-channel') || '';
          try {
            var url = new URL(window.location.href);
            if (tag) url.searchParams.set('channel', tag); else url.searchParams.delete('channel');
            window.history.replaceState(null, '', url.pathname + url.search);
          } catch (e) {}
          applyChannel(tag);
        });
      });

      try {
        var initTag = new URLSearchParams(window.location.search).get('channel') || '';
        if (initTag && pills.some(function(p) { return p.getAttribute('data-channel') === initTag; })) {
          applyChannel(initTag);
        }
      } catch (e) {}
    }
  }

  document.querySelectorAll('[data-channel-bar]').forEach(function(bar) {
    var toggleBtn = bar.querySelector('.channel-expand-btn');
    if (!toggleBtn) return;
    toggleBtn.addEventListener('click', function() {
      var expanded = bar.classList.toggle('expanded');
      toggleBtn.setAttribute('aria-expanded', expanded ? 'true' : 'false');
      toggleBtn.setAttribute('aria-label', expanded ? '收起标签栏' : '展开全部标签');
    });
  });
})();
</script>"#;

const TAG_FILTER_SCRIPT: &str = r#"<script>
(function(){
  var buttons = Array.prototype.slice.call(document.querySelectorAll('.tag-filter-btn'));
  var feed = document.getElementById('tag-post-list');
  var statusText = document.getElementById('tag-status-text');
  var clearBtn = document.getElementById('tag-clear-btn');
  var emptyEl = document.getElementById('tag-empty');
  if (!buttons.length || !feed) return;

  var cards = feed._allCards || Array.prototype.slice.call(feed.querySelectorAll('.note-card'));
  feed._allCards = cards;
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
        statusText.textContent = '全部笔记 · 共 ' + visibleCount + ' 篇';
      } else {
        statusText.textContent = '已选 ' + activeList.map(function(t){ return '#' + t; }).join(' ') + ' · 匹配 ' + visibleCount + ' 篇';
      }
    }
    if (window.__relayoutWaterfalls) window.__relayoutWaterfalls();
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

  // 3. Pet the Cat / Like button
  var petBtn = document.getElementById('pet-btn');
  if (petBtn) {
    var key = 'cat-blog-pet:' + petBtn.getAttribute('data-slug');
    var label = petBtn.querySelector('.pet-label');
    var kaomoji = petBtn.querySelector('.pet-kaomoji');
    function render(petted) {
      petBtn.classList.toggle('petted', petted);
      petBtn.setAttribute('aria-pressed', petted ? 'true' : 'false');
      if (kaomoji) kaomoji.textContent = petted ? 'ฅ^≧ﻌ≦^ฅ' : 'ฅ^•ﻌ•^ฅ';
      if (label) label.textContent = petted ? '已喜欢 · 呼噜呼噜~' : '喜欢 / 摸摸猫';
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

  // 4. Sticky / Floating collapsible TOC + scroll spy
  var inlineToc = document.getElementById('inline-toc');
  var floatToc = document.getElementById('floating-toc');
  var floatToggle = document.getElementById('floating-toc-toggle');
  if (floatToc && floatToggle) {
    var narrowQuery = window.matchMedia('(max-width: 1220px)');
    var savedState = null;
    try { savedState = localStorage.getItem('cat-blog-float-toc'); } catch (e) {}

    function setCollapsed(collapsed, persist) {
      floatToc.classList.toggle('collapsed', collapsed);
      floatToggle.setAttribute('aria-expanded', collapsed ? 'false' : 'true');
      if (persist) {
        try { localStorage.setItem('cat-blog-float-toc', collapsed ? 'collapsed' : 'open'); } catch (e) {}
      }
    }

    function syncMode() {
      if (narrowQuery.matches) {
        setCollapsed(true, false);
      } else {
        setCollapsed(savedState === 'collapsed', false);
      }
    }
    syncMode();
    if (narrowQuery.addEventListener) {
      narrowQuery.addEventListener('change', syncMode);
    }

    floatToggle.addEventListener('click', function() {
      var next = !floatToc.classList.contains('collapsed');
      setCollapsed(next, !narrowQuery.matches);
    });

    if (inlineToc && 'IntersectionObserver' in window) {
      var io = new IntersectionObserver(function(entries) {
        entries.forEach(function(entry) {
          var scrolledPast = !entry.isIntersecting && entry.boundingClientRect.top < 0;
          floatToc.classList.toggle('visible', scrolledPast);
        });
      }, { threshold: 0 });
      io.observe(inlineToc);
    } else {
      floatToc.classList.add('visible');
    }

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

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ActiveNav {
    Home,
    Blog,
    Tags,
    Now,
    About,
    None,
}

fn render_avatar(cfg: &SiteConfig) -> String {
    if let Some(ref url) = cfg.avatar {
        format!(
            "<img class=\"avatar-img\" src=\"{}\" alt=\"{}\">",
            escape_html(url),
            escape_html(&cfg.author)
        )
    } else {
        CAT_AVATAR_SVG.to_string()
    }
}

fn render_brand_badge(cfg: &SiteConfig) -> String {
    if let Some(ref url) = cfg.avatar {
        format!(
            "<span class=\"brand-avatar\"><img class=\"avatar-img\" src=\"{}\" alt=\"{}\"></span>",
            escape_html(url),
            escape_html(&cfg.title)
        )
    } else {
        "<span class=\"brand-badge\" aria-hidden=\"true\">猫</span>".to_string()
    }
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

    let side_link = |href: &str, label: &str, icon: &str, nav: ActiveNav| -> String {
        let cls = if active == nav {
            "side-link active"
        } else {
            "side-link"
        };
        format!("<a class=\"{cls}\" href=\"{href}\"><span class=\"side-icon\">{icon}</span><span>{label}</span></a>")
    };

    let favicon_href = cfg
        .avatar
        .as_deref()
        .map(escape_html)
        .unwrap_or_else(|| FAVICON_DATA_URI.to_string());
    let brand_badge = render_brand_badge(cfg);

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
  <header class="topbar">
    <div class="topbar-inner">
      <a class="site-brand" href="/">
        {brand_badge}
        <span class="brand-title">{site_title}</span>
        <span class="brand-kaomoji" aria-hidden="true">{kaomoji}</span>
      </a>
      <button type="button" class="search-pill-trigger" data-search-open aria-label="搜索笔记" title="搜索笔记 (⌘K)">
        <span class="search-pill-left">
          {search_icon}
          <span class="search-pill-placeholder">搜索笔记、标签或关键词…</span>
        </span>
        <kbd>⌘K</kbd>
      </button>
      <div class="topbar-actions">
        <a class="circle-btn rss-btn" href="/feed.xml" aria-label="RSS 订阅" title="RSS 订阅">RSS</a>
        <button id="theme-toggle" class="circle-btn" type="button" aria-label="切换深浅色模式">☾</button>
      </div>
    </div>
  </header>

  <div class="app-shell">
    <aside class="sidebar" aria-label="侧边导航">
      <nav class="side-nav" aria-label="主导航">
        {nav_home}
        {nav_blog}
        {nav_tags}
        {nav_now}
        {nav_about}
      </nav>
      <div class="sidebar-card">
        <div class="sidebar-card-title">{site_title}</div>
        <p class="sidebar-card-desc">{site_desc}</p>
        <div class="sidebar-card-foot">
          <span>Rust 编译驱动</span>
          <a href="/feed.xml">RSS ↗</a>
        </div>
      </div>
    </aside>

    <div class="content-area">
      <main class="main-content">
{main_html}
      </main>
      <footer class="site-footer">
        <span>{kaomoji} {site_title} · 由 Rust 编译引擎强力驱动</span>
        <span><a href="/feed.xml">RSS 订阅</a> · <a href="/blog/">全部笔记</a> · <a href="/about/">关于</a></span>
      </footer>
    </div>
  </div>

  <div id="search-overlay" class="search-overlay" aria-hidden="true">
    <div class="search-dialog" role="dialog" aria-modal="true" aria-label="站内搜索">
      <div class="search-input-wrap">
        {search_icon}
        <input id="search-input" class="search-input" type="search" placeholder="搜索笔记标题、摘要或标签…" autocomplete="off">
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
        favicon = favicon_href,
        brand_badge = brand_badge,
        site_title = escape_html(&cfg.title),
        site_desc = escape_html(&cfg.description),
        kaomoji = escape_html(&cfg.kaomoji),
        search_icon = SEARCH_ICON_SVG,
        theme_init = THEME_INIT_SCRIPT,
        extra_top = extra_top,
        nav_home = side_link("/", "发现", ICON_DISCOVER, ActiveNav::Home),
        nav_blog = side_link("/blog/", "笔记", ICON_NOTES, ActiveNav::Blog),
        nav_tags = side_link("/tags/", "标签", ICON_TAGS, ActiveNav::Tags),
        nav_now = side_link("/now/", "近况", ICON_NOW, ActiveNav::Now),
        nav_about = side_link("/about/", "关于", ICON_ABOUT, ActiveNav::About),
        main_html = main_html,
        global_ui = GLOBAL_UI_SCRIPT,
        extra_script = extra_script,
    )
}

fn short_date(date: &str) -> &str {
    // Convert "2026-12-04" -> "12-04" for compact card footers when standard YYYY-MM-DD
    if date.len() == 10 && date.as_bytes()[4] == b'-' && date.as_bytes()[7] == b'-' {
        &date[5..]
    } else {
        date
    }
}

fn render_waterfall_cards(cfg: &SiteConfig, posts: &[&Post], list_id: Option<&str>) -> String {
    if posts.is_empty() {
        return "<div class=\"empty-state\">还没有发布笔记，去 <code>markdown/posts/</code> 写下第一篇吧 ฅ^•ﻌ•^ฅ</div>".to_string();
    }
    let id_attr = list_id
        .map(|id| format!(" id=\"{id}\""))
        .unwrap_or_default();
    let mut out = format!("<div{id_attr} class=\"waterfall-feed\">\n");

    for post in posts {
        let slug_enc = percent_encode_segment(&post.slug);
        let data_tags = escape_html(&post.tags.join("\u{001f}"));
        let first_tag = post.tags.first().map(|s| s.as_str());

        let cover_html = if let Some(ref img_url) = post.cover_image {
            let ratio_style = if post.cover_ratio != "auto" {
                format!(" style=\"aspect-ratio: {};\"", escape_html(&post.cover_ratio))
            } else {
                String::new()
            };
            let tag_badge = first_tag
                .map(|t| format!("<span class=\"cover-pill\">#{}</span>", escape_html(t)))
                .unwrap_or_default();
            let sub_html = if !post.description.is_empty() && post.description != post.title {
                format!(
                    "<p class=\"cover-caption-desc\">{}</p>",
                    escape_html(&post.description)
                )
            } else {
                String::new()
            };
            format!(
                r#"      <div class="note-cover note-cover-img"{ratio_style}>
        <img src="{src}" alt="{alt}" loading="lazy">
        {tag_badge}
        <span class="cover-readtime">{mins} min</span>
        <div class="cover-caption">
          <div class="cover-caption-title">{alt}</div>
          {sub_html}
        </div>
      </div>"#,
                ratio_style = ratio_style,
                src = escape_html(img_url),
                alt = escape_html(&post.title),
                tag_badge = tag_badge,
                mins = post.reading_minutes,
                sub_html = sub_html,
            )
        } else {
            let ratio_style = format!(" style=\"aspect-ratio: {};\"", escape_html(&post.cover_ratio));
            let tag_badge = first_tag
                .map(|t| format!("<span class=\"typo-badge\">#{}</span>", escape_html(t)))
                .unwrap_or_else(|| "<span class=\"typo-badge\">笔记</span>".to_string());
            let show_sub = !post.description.is_empty() && post.description != post.title;
            let sub_html = if show_sub {
                format!("<p class=\"typo-sub\">{}</p>", escape_html(&post.description))
            } else {
                String::new()
            };
            format!(
                r#"      <div class="note-cover note-cover-typo theme-{theme}"{ratio_style}>
        <div class="typo-top">
          {tag_badge}
          <span class="typo-mins">{mins} min</span>
        </div>
        <div class="typo-center">
          <div class="typo-headline">{headline}</div>
          {sub_html}
        </div>
        <div class="typo-bottom">
          <span class="typo-mark">{kaomoji}</span>
          <span class="typo-date">{date}</span>
        </div>
      </div>"#,
                theme = escape_html(&post.cover_theme),
                ratio_style = ratio_style,
                tag_badge = tag_badge,
                mins = post.reading_minutes,
                headline = escape_html(&post.title),
                sub_html = sub_html,
                kaomoji = escape_html(&cfg.kaomoji),
                date = escape_html(&post.date),
            )
        };

        out.push_str(&format!(
            r#"  <article class="note-card" data-tags="{data_tags}" data-slug="{slug_attr}">
    <a class="note-cover-link" href="/blog/{slug_enc}/" aria-label="阅读：{title}">
{cover_html}
    </a>
    <div class="note-body">
      <div class="note-meta">
        <a class="note-author" href="/about/">
          <span class="author-avatar">{avatar}</span>
          <span class="author-name">{author}</span>
          <time class="note-date" datetime="{date}">{short_date}</time>
        </a>
        <button type="button" class="like-btn" data-slug="{slug_attr}" aria-pressed="false" aria-label="喜欢这篇笔记">
          {heart}
          <span class="like-label">喜欢</span>
        </button>
      </div>
    </div>
  </article>
"#,
            data_tags = data_tags,
            slug_attr = escape_html(&post.slug),
            slug_enc = slug_enc,
            title = escape_html(&post.title),
            cover_html = cover_html,
            avatar = render_avatar(cfg),
            author = escape_html(&cfg.author),
            date = escape_html(&post.date),
            short_date = escape_html(short_date(&post.date)),
            heart = HEART_ICON_SVG,
        ));
    }

    out.push_str("</div>\n");
    out
}

fn render_channel_strip(all_tags: &[(String, usize)], feed_id: &str) -> String {
    let mut out = String::from("<div class=\"channel-bar\" data-channel-bar>\n");
    out.push_str(&format!(
        "  <div class=\"channel-strip\" data-channel-filter=\"{feed_id}\" role=\"tablist\" aria-label=\"频道筛选\">\n"
    ));
    out.push_str("    <button type=\"button\" class=\"channel-pill active\" data-channel=\"\" aria-pressed=\"true\">推荐</button>\n");
    for (tag, count) in all_tags {
        out.push_str(&format!(
            "    <button type=\"button\" class=\"channel-pill\" data-channel=\"{attr}\" aria-pressed=\"false\">{name}<span class=\"pill-count\">{count}</span></button>\n",
            attr = escape_html(tag),
            name = escape_html(tag),
            count = count,
        ));
    }
    out.push_str("  </div>\n");
    if !all_tags.is_empty() {
        out.push_str(
            r#"  <button type="button" class="channel-expand-btn" aria-expanded="false" aria-label="展开全部标签">
    <span class="toggle-expand">展开</span>
    <span class="toggle-collapse">收起</span>
    <svg class="tag-cloud-chevron" width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><polyline points="6 9 12 15 18 9"/></svg>
  </button>
"#,
        );
    }
    out.push_str("</div>\n");
    out
}

fn render_tags_bar(all_tags: &[(String, usize)], active_tag: Option<&str>) -> String {
    if all_tags.is_empty() {
        return String::new();
    }
    let mut out = format!(
        r#"<details class="tag-cloud-panel" open>
  <summary class="tag-cloud-summary">
    <span class="tag-cloud-title">全部标签 <span class="tag-cloud-count">{count}</span></span>
    <span class="tag-cloud-toggle">
      <span class="toggle-collapse">收起</span>
      <span class="toggle-expand">展开</span>
      <svg class="tag-cloud-chevron" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><polyline points="6 9 12 15 18 9"/></svg>
    </span>
  </summary>
  <div class="tag-cloud-list" aria-label="标签导航">
"#,
        count = all_tags.len(),
    );
    for (tag, count) in all_tags {
        let is_active = active_tag == Some(tag.as_str());
        let cls = if is_active {
            "channel-pill active"
        } else {
            "channel-pill"
        };
        out.push_str(&format!(
            "    <a class=\"{cls}\" href=\"/tags/{href}/\">#{name}<span class=\"pill-count\">{count}</span></a>\n",
            href = percent_encode_segment(tag),
            name = escape_html(tag),
            count = count,
        ));
    }
    out.push_str("  </div>\n</details>\n");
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
    <span class="floating-toc-chevron" aria-hidden="true"><svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><polyline points="18 15 12 9 6 15"/></svg></span>
  </button>
  <nav id="floating-toc-body" class="floating-toc-body">
    <div class="floating-toc-inner">
      <ul class="floating-toc-list">
{items}      </ul>
    </div>
  </nav>
</aside>"#
    )
}

pub fn render_home(
    cfg: &SiteConfig,
    intro_html: &str,
    posts: &[Post],
    all_tags: &[(String, usize)],
) -> String {
    let pinned_refs: Vec<&Post> = posts.iter().filter(|p| p.pinned).collect();
    let pinned_section = if pinned_refs.is_empty() {
        format!(
            r#"<div class="section-head">
  <h2>置顶笔记</h2>
  <a class="section-more" href="/blog/">查看全部 {post_count} 篇笔记 →</a>
</div>
<div class="empty-state">ฅ^•ﻌ•^ฅ 还没有置顶笔记，去 <a href="/blog/">全部笔记</a> 逛逛吧</div>"#,
            post_count = posts.len(),
        )
    } else {
        let cards = render_waterfall_cards(cfg, &pinned_refs, Some("home-feed"));
        format!(
            r#"<div class="section-head">
  <h2>置顶笔记 <span class="section-count">{pinned_count}</span></h2>
  <a class="section-more" href="/blog/">查看全部 {post_count} 篇笔记 →</a>
</div>
{cards}"#,
            pinned_count = pinned_refs.len(),
            post_count = posts.len(),
            cards = cards,
        )
    };

    let main_html = format!(
        r#"<section class="profile-banner">
  <div class="profile-banner-aside">
    <div class="profile-banner-avatar">{avatar}</div>
    <div class="profile-banner-vine">
      {banner_monkey}
    </div>
  </div>
  <div class="profile-banner-body">
    <div class="profile-banner-intro">{intro_html}</div>
    <div class="profile-banner-stats">
      <a href="/blog/"><strong>{post_count}</strong> 篇笔记</a>
      <span class="stat-sep">·</span>
      <a href="/tags/"><strong>{tag_count}</strong> 个标签</a>
      <span class="stat-sep">·</span>
      <a href="/now/">近况</a>
      <span class="stat-sep">·</span>
      <a href="/feed.xml">RSS 订阅 ↗</a>
    </div>
  </div>
  {banner_cat}
</section>
{pinned_section}"#,
        avatar = render_avatar(cfg),
        banner_monkey = BANNER_MONKEY_SVG,
        intro_html = intro_html,
        post_count = posts.len(),
        tag_count = all_tags.len(),
        banner_cat = BANNER_CAT_SVG,
        pinned_section = pinned_section,
    );

    render_layout(
        cfg,
        &cfg.title,
        &cfg.description,
        ActiveNav::Home,
        &main_html,
        "",
        WATERFALL_SCRIPT,
    )
}

pub fn render_blog_index(
    cfg: &SiteConfig,
    posts: &[Post],
    all_tags: &[(String, usize)],
) -> String {
    let refs: Vec<&Post> = posts.iter().collect();
    let channels = render_channel_strip(all_tags, "blog-feed");
    let cards = render_waterfall_cards(cfg, &refs, Some("blog-feed"));

    let main_html = format!(
        r#"<div class="page-head">
  <h1>全部笔记</h1>
  <span class="page-head-meta">共 {count} 篇 · 按时间倒序</span>
</div>
{channels}
{cards}
<div id="channel-empty" class="empty-state" hidden>ฅ(º ﾛ º ฅ) 这个频道还没有笔记</div>"#,
        count = posts.len(),
        channels = channels,
        cards = cards,
    );

    render_layout(
        cfg,
        "全部笔记",
        &format!("{} 的全部笔记", cfg.title),
        ActiveNav::Blog,
        &main_html,
        "",
        WATERFALL_SCRIPT,
    )
}

pub fn render_tags_index(
    cfg: &SiteConfig,
    posts: &[Post],
    all_tags: &[(String, usize)],
) -> String {
    let refs: Vec<&Post> = posts.iter().collect();
    let mut buttons_html = format!(
        r#"<details class="tag-cloud-panel" open>
  <summary class="tag-cloud-summary">
    <span class="tag-cloud-title">全部标签 <span class="tag-cloud-count">{count}</span></span>
    <span class="tag-cloud-toggle">
      <span class="toggle-collapse">收起</span>
      <span class="toggle-expand">展开</span>
      <svg class="tag-cloud-chevron" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><polyline points="6 9 12 15 18 9"/></svg>
    </span>
  </summary>
  <div class="tag-cloud-list" role="group" aria-label="多标签组合筛选">
"#,
        count = all_tags.len(),
    );
    for (tag, count) in all_tags {
        buttons_html.push_str(&format!(
            "    <button type=\"button\" class=\"channel-pill tag-filter-btn\" data-tag=\"{attr}\" aria-pressed=\"false\">#{name}<span class=\"pill-count\">{count}</span></button>\n",
            attr = escape_html(tag),
            name = escape_html(tag),
            count = count,
        ));
    }
    buttons_html.push_str("  </div>\n</details>\n");

    let main_html = format!(
        r#"<div class="page-head">
  <h1>标签广场</h1>
  <span class="page-head-meta">共 {tag_count} 个标签 · 点击可多选组合筛选</span>
</div>
{buttons_html}
<div class="tag-filter-status">
  <span id="tag-status-text">全部笔记 · 共 {post_count} 篇</span>
  <button id="tag-clear-btn" class="tag-clear-btn" type="button" hidden>清除筛选</button>
</div>
{cards}
<div id="tag-empty" class="empty-state" hidden>ฅ(º ﾛ º ฅ) 没有同时包含这些标签的笔记</div>"#,
        tag_count = all_tags.len(),
        buttons_html = buttons_html,
        post_count = posts.len(),
        cards = render_waterfall_cards(cfg, &refs, Some("tag-post-list")),
    );

    let combined_script = format!("{WATERFALL_SCRIPT}\n{TAG_FILTER_SCRIPT}");

    render_layout(
        cfg,
        "标签广场",
        &format!("{} 的全部标签与筛选", cfg.title),
        ActiveNav::Tags,
        &main_html,
        "",
        &combined_script,
    )
}

pub fn render_tag_page(
    cfg: &SiteConfig,
    tag: &str,
    posts: &[&Post],
    all_tags: &[(String, usize)],
) -> String {
    let mut main_html = format!(
        "<div class=\"page-head\"><h1>#{}</h1><a class=\"back-link\" href=\"/tags/\">← 返回标签广场</a></div>\n",
        escape_html(tag)
    );
    main_html.push_str(&render_tags_bar(all_tags, Some(tag)));
    main_html.push_str(&render_waterfall_cards(cfg, posts, None));

    render_layout(
        cfg,
        &format!("#{tag}"),
        &format!("标签 #{tag} 下的笔记"),
        ActiveNav::Tags,
        &main_html,
        "",
        WATERFALL_SCRIPT,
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
        tags_html.push_str("<div class=\"article-tags\">");
        for tag in &post.tags {
            tags_html.push_str(&format!(
                "<a class=\"article-tag\" href=\"/tags/{href}/\">#{name}</a>",
                href = percent_encode_segment(tag),
                name = escape_html(tag),
            ));
        }
        tags_html.push_str("</div>");
    }

    let cover_hero_html = post
        .cover_image
        .as_ref()
        .map(|url| {
            format!(
                "<figure class=\"article-cover\"><img src=\"{}\" alt=\"{}\"></figure>",
                escape_html(url),
                escape_html(&post.title)
            )
        })
        .unwrap_or_default();

    let toc_html = render_toc(&post.toc);
    let floating_toc_html = render_floating_toc(&post.toc);

    let mut post_nav_html = String::new();
    if prev_post.is_some() || next_post.is_some() {
        post_nav_html.push_str("<nav class=\"post-nav\" aria-label=\"相邻笔记\">\n");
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

    let has_toc = !floating_toc_html.is_empty();
    let layout_class = if has_toc {
        "article-layout has-toc"
    } else {
        "article-layout"
    };

    let main_html = format!(
        r#"<div class="{layout_class}">
  <div class="article-container">
    <div class="article-breadcrumb">
      <a class="back-link" href="/">← 返回瀑布流</a>
    </div>
    <article class="article-card">
      {cover_hero_html}
      <div class="post-header">
        <h1>{title}</h1>
        <div class="post-meta">
          <span class="meta-author">
            <span class="author-avatar">{avatar}</span>
            <span>{author}</span>
          </span>
          <span>·</span>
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
          <span class="pet-label">喜欢 / 摸摸猫</span>
        </button>
        <a class="back-link" href="/blog/">查看全部笔记 →</a>
      </div>
    </article>
    {post_nav_html}
  </div>
  {floating_toc_html}
</div>"#,
        layout_class = layout_class,
        cover_hero_html = cover_hero_html,
        title = escape_html(&post.title),
        avatar = render_avatar(cfg),
        author = escape_html(&cfg.author),
        date = escape_html(&post.date),
        mins = post.reading_minutes,
        tags_html = tags_html,
        toc_html = toc_html,
        content = post.html_content,
        slug_attr = escape_html(&post.slug),
        post_nav_html = post_nav_html,
        floating_toc_html = floating_toc_html,
    );

    let extra_top = "<div id=\"reading-progress\" class=\"reading-progress\" aria-hidden=\"true\"></div>";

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
        r#"<div class="article-container">
  <article class="article-card">
    <div class="post-header"><h1>{title}</h1></div>
    <div class="post-content">
{content}
    </div>
  </article>
</div>"#,
        title = escape_html(&page.title),
        content = page.html_content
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
    let main_html = r#"<div class="article-container">
  <div class="not-found">
    <div class="big-cat">ฅ(º ﾛ º ฅ)</div>
    <h1>404 — 这只猫走丢了</h1>
    <p>你访问的页面不存在，或者已经被猫猫藏起来了。</p>
    <div class="not-found-actions">
      <a class="primary-pill-btn" href="/">回到发现页</a>
      <a class="secondary-pill-btn" href="/blog/">看看全部笔记</a>
    </div>
  </div>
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
