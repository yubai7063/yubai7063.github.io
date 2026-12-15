mod config;
mod markdown;
mod rhine;
mod rss;
mod search;
mod template;

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};

use config::{
    Page, Post, SiteConfig, date_from_filename, parse_frontmatter, pick_cover_ratio,
    pick_cover_theme, slug_from_filename,
};
use markdown::{estimate_reading_minutes, extract_excerpt, extract_first_image, render_markdown};
use rss::render_rss;
use search::render_search_index;
use template::{
    ActiveNav, STYLE_CSS, render_404, render_blog_index, render_home, render_post_page,
    render_static_page, render_tag_page, render_tags_index,
};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let (input_dir, output_dir) = resolve_default_dirs();

    match args.first().map(|s| s.as_str()) {
        None | Some("build") => {
            let (inp, out, theme) = build_options(&args, input_dir, output_dir);
            if let Err(err) = build_site(&inp, &out, theme) {
                eprintln!("构建失败: {err}");
                std::process::exit(1);
            }
        }
        Some("serve") => {
            let (inp, out, theme) = build_options(&args, input_dir, output_dir);
            let port = parse_port_flag(&args).unwrap_or(8080);
            if let Err(err) = build_site(&inp, &out, theme) {
                eprintln!("构建失败: {err}");
                std::process::exit(1);
            }
            if let Err(err) = serve_dir(&out, port) {
                eprintln!("本地预览服务启动失败: {err}");
                std::process::exit(1);
            }
        }
        Some("help") | Some("-h") | Some("--help") => {
            print_help();
        }
        Some(other) => {
            eprintln!("未知子命令: {other}");
            print_help();
            std::process::exit(1);
        }
    }
}

fn print_help() {
    println!(
        r#"cat-blog-engine ฅ^•ﻌ•^ฅ — 极简 Markdown -> HTML 博客编译引擎

用法:
  cat-blog-engine [build] [--input <dir>] [--output <dir>] [--theme <plain|rhine>]
  cat-blog-engine serve   [--port <port>] [--input <dir>] [--output <dir>] [--theme <plain|rhine>]
  cat-blog-engine --help

默认目录:
  --input   markdown/
  --theme   plain（默认）或 rhine
  --output  plain: html/；rhine: html-rhine/
"#
    );
}

/// Support running from either the repository root or inside `engine/`.
fn resolve_default_dirs() -> (PathBuf, PathBuf) {
    if Path::new("markdown").is_dir() {
        (PathBuf::from("markdown"), PathBuf::from("html"))
    } else if Path::new("../markdown").is_dir() {
        (PathBuf::from("../markdown"), PathBuf::from("../html"))
    } else {
        (PathBuf::from("markdown"), PathBuf::from("html"))
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Theme {
    Plain,
    Rhine,
}

fn build_options(args: &[String], inp: PathBuf, out: PathBuf) -> (PathBuf, PathBuf, Theme) {
    match parse_build_options(args, inp, out) {
        Ok(options) => options,
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(2);
        }
    }
}

fn parse_build_options(
    args: &[String],
    mut inp: PathBuf,
    out: PathBuf,
) -> Result<(PathBuf, PathBuf, Theme), String> {
    let mut output = None;
    let mut theme = Theme::Plain;
    let mut i = 0;
    while i < args.len() {
        let flag = args[i].as_str();
        match flag {
            "--input" | "-i" | "--output" | "-o" | "--theme" | "--port" | "-p" => {
                let value = args
                    .get(i + 1)
                    .filter(|v| !v.starts_with('-'))
                    .ok_or_else(|| format!("{flag} 缺少参数"))?;
                match flag {
                    "--input" | "-i" => inp = PathBuf::from(value),
                    "--output" | "-o" => output = Some(PathBuf::from(value)),
                    "--theme" => {
                        theme = match value.as_str() {
                            "plain" => Theme::Plain,
                            "rhine" => Theme::Rhine,
                            other => return Err(format!("未知主题: {other}；可选 plain 或 rhine")),
                        }
                    }
                    _ => {}
                }
                i += 2;
            }
            _ => i += 1,
        }
    }
    let out = output.unwrap_or_else(|| {
        if theme == Theme::Rhine {
            out.with_file_name("html-rhine")
        } else {
            out
        }
    });
    Ok((inp, out, theme))
}

fn parse_port_flag(args: &[String]) -> Option<u16> {
    let mut i = 0;
    while i < args.len() {
        if (args[i] == "--port" || args[i] == "-p") && i + 1 < args.len() {
            return args[i + 1].parse::<u16>().ok();
        }
        i += 1;
    }
    None
}

fn build_site(input_dir: &Path, output_dir: &Path, theme: Theme) -> Result<(), String> {
    if !input_dir.is_dir() {
        return Err(format!("找不到 Markdown 目录: {}", input_dir.display()));
    }

    let cfg = SiteConfig::load(&input_dir.join("site.toml"));

    // Clean and recreate output directory
    if output_dir.exists() {
        fs::remove_dir_all(output_dir)
            .map_err(|e| format!("清理输出目录 {} 失败: {e}", output_dir.display()))?;
    }
    fs::create_dir_all(output_dir)
        .map_err(|e| format!("创建输出目录 {} 失败: {e}", output_dir.display()))?;

    // 1. Write static assets (.nojekyll, style.css)
    write_file(&output_dir.join(".nojekyll"), "")?;
    write_file(&output_dir.join("style.css"), STYLE_CSS)?;

    // Copy optional markdown/assets -> html/assets
    let assets_src = input_dir.join("assets");
    if assets_src.is_dir() {
        copy_dir_recursive(&assets_src, &output_dir.join("assets"))?;
    }

    // 2. Load & compile all posts from markdown/posts/*.md
    let mut posts = load_posts(&input_dir.join("posts"))?;
    // Sort newest first (date descending, then slug descending)
    posts.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| b.slug.cmp(&a.slug)));

    // Collect tags with counts (sorted by count desc, then tag name asc)
    let mut tag_map: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (idx, post) in posts.iter().enumerate() {
        for tag in &post.tags {
            tag_map.entry(tag.clone()).or_default().push(idx);
        }
    }
    let mut all_tags: Vec<(String, usize)> = tag_map
        .iter()
        .map(|(k, v)| (k.clone(), v.len()))
        .collect();
    all_tags.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    // 3. Render Home page (markdown/index.md)
    let intro_html = match fs::read_to_string(input_dir.join("index.md")) {
        Ok(raw) => {
            let (_fm, body) = parse_frontmatter(&raw);
            render_markdown(body).html
        }
        Err(_) => format!("<p>欢迎来到 {} {}</p>", cfg.title, cfg.kaomoji),
    };
    write_file(
        &output_dir.join("index.html"),
        &render_home(&cfg, &intro_html, &posts, &all_tags),
    )?;

    // 4. Only the blog index changes in the experimental build.
    let blog_dir = output_dir.join("blog");
    let blog_index = match theme {
        Theme::Plain => render_blog_index(&cfg, &posts, &all_tags),
        Theme::Rhine => {
            write_file(&output_dir.join("rhine.css"), rhine::STYLE)?;
            write_file(&output_dir.join("rhine.js"), rhine::SCRIPT)?;
            let bundle = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../rhine-frontend/dist/rhine-scene.js");
            let scene = fs::read_to_string(&bundle).unwrap_or_else(|_| {
                eprintln!("未发现 3D 前端编译产物；保留文字目录。运行 npm --prefix rhine-frontend run preview 可预览完整版。");
                String::from("// Optional Three.js scene bundle not built. The text index remains usable.")
            });
            write_file(&output_dir.join("rhine-scene.js"), &scene)?;
            rhine::render_index(&cfg, &posts)
        }
    };
    write_file(&blog_dir.join("index.html"), &blog_index)?;

    // 5. Render each Post (/blog/<slug>/index.html) with prev/next links
    for (idx, post) in posts.iter().enumerate() {
        // posts are sorted newest-first:
        // prev_post (older) = idx + 1, next_post (newer) = idx - 1
        let prev_post = posts.get(idx + 1);
        let next_post = if idx > 0 { posts.get(idx - 1) } else { None };
        let dest = output_dir.join("blog").join(&post.slug).join("index.html");
        write_file(&dest, &render_post_page(&cfg, post, prev_post, next_post))?;
    }

    // 6. Render Tags overview (/tags/index.html) & individual Tag pages (/tags/<tag>/index.html)
    write_file(
        &output_dir.join("tags").join("index.html"),
        &render_tags_index(&cfg, &posts, &all_tags),
    )?;
    for (tag, indices) in &tag_map {
        let tagged_posts: Vec<&Post> = indices.iter().map(|&i| &posts[i]).collect();
        let dest = output_dir.join("tags").join(tag).join("index.html");
        write_file(&dest, &render_tag_page(&cfg, tag, &tagged_posts, &all_tags))?;
    }

    // 7. Render standalone pages (markdown/*.md except index.md)
    let mut page_count = 0usize;
    let entries = fs::read_dir(input_dir)
        .map_err(|e| format!("读取目录 {} 失败: {e}", input_dir.display()))?;
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() || path.extension().and_then(|e| e.to_str()) != Some("md") {
            continue;
        }
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
        if stem.is_empty() || stem == "index" {
            continue;
        }
        let raw = fs::read_to_string(&path)
            .map_err(|e| format!("读取页面 {} 失败: {e}", path.display()))?;
        let (fm, body) = parse_frontmatter(&raw);
        if fm.draft {
            continue;
        }
        let slug = fm.slug.unwrap_or_else(|| stem.to_string());
        let title = if fm.title.is_empty() {
            slug.clone()
        } else {
            fm.title
        };
        let description = fm
            .description
            .unwrap_or_else(|| extract_excerpt(body, 120));
        let page = Page {
            title,
            description,
            html_content: render_markdown(body).html,
        };
        let active = match slug.as_str() {
            "about" => ActiveNav::About,
            "now" => ActiveNav::Now,
            _ => ActiveNav::None,
        };
        let dest = output_dir.join(&slug).join("index.html");
        write_file(&dest, &render_static_page(&cfg, &page, active))?;
        page_count += 1;
    }

    // 8. Render 404.html, feed.xml & search.json
    write_file(&output_dir.join("404.html"), &render_404(&cfg))?;
    write_file(&output_dir.join("feed.xml"), &render_rss(&cfg, &posts))?;
    write_file(&output_dir.join("search.json"), &render_search_index(&posts))?;

    println!(
        "ฅ^•ﻌ•^ฅ 构建完成! {} 篇文章, {} 个页面, {} 个标签 -> {}",
        posts.len(),
        page_count + 1,
        all_tags.len(),
        output_dir.display()
    );

    Ok(())
}

fn load_posts(posts_dir: &Path) -> Result<Vec<Post>, String> {
    let mut posts = Vec::new();
    if !posts_dir.is_dir() {
        return Ok(posts);
    }

    let entries = fs::read_dir(posts_dir)
        .map_err(|e| format!("读取文章目录 {} 失败: {e}", posts_dir.display()))?;

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() || path.extension().and_then(|e| e.to_str()) != Some("md") {
            continue;
        }
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("post");
        let raw = fs::read_to_string(&path)
            .map_err(|e| format!("读取文章 {} 失败: {e}", path.display()))?;
        let (fm, body) = parse_frontmatter(&raw);
        if fm.draft {
            continue;
        }

        let slug = fm.slug.unwrap_or_else(|| slug_from_filename(stem));
        let date = if !fm.date.is_empty() {
            fm.date
        } else {
            date_from_filename(stem).unwrap_or_else(|| "1970-01-01".to_string())
        };
        let title = if fm.title.is_empty() {
            slug.clone()
        } else {
            fm.title
        };
        let description = fm
            .description
            .unwrap_or_else(|| extract_excerpt(body, 140));
        let reading_minutes = estimate_reading_minutes(body);
        let rendered = render_markdown(body);
        let cover_image = fm.cover.or_else(|| extract_first_image(body));
        let cover_theme = pick_cover_theme(&slug, fm.cover_color.as_deref());
        let cover_ratio =
            pick_cover_ratio(&slug, cover_image.is_some(), fm.cover_ratio.as_deref());

        posts.push(Post {
            title,
            date,
            slug,
            description,
            tags: fm.tags,
            pinned: fm.pinned,
            reading_minutes,
            html_content: rendered.html,
            toc: rendered.toc,
            cover_image,
            cover_ratio,
            cover_theme,
            cover_quote: fm.cover_quote,
        });
    }

    Ok(posts)
}

fn write_file(path: &Path, content: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("创建目录 {} 失败: {e}", parent.display()))?;
    }
    fs::write(path, content).map_err(|e| format!("写入文件 {} 失败: {e}", path.display()))
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), String> {
    fs::create_dir_all(dst).map_err(|e| format!("创建目录 {} 失败: {e}", dst.display()))?;
    for entry in fs::read_dir(src)
        .map_err(|e| format!("读取目录 {} 失败: {e}", src.display()))?
        .flatten()
    {
        let from = entry.path();
        let to = dst.join(entry.file_name());
        if from.is_dir() {
            copy_dir_recursive(&from, &to)?;
        } else if from.is_file() {
            fs::copy(&from, &to)
                .map_err(|e| format!("复制文件 {} 失败: {e}", from.display()))?;
        }
    }
    Ok(())
}

/// Minimal zero-dependency local HTTP preview server for `html/`.
fn serve_dir(root: &Path, port: u16) -> Result<(), String> {
    use std::time::Duration;

    let addr = format!("127.0.0.1:{port}");
    let listener =
        TcpListener::bind(&addr).map_err(|e| format!("无法绑定 {addr}: {e}"))?;
    println!("本地预览已启动: http://{addr}/ (按 Ctrl+C 停止)");

    let root = root.to_path_buf();
    for stream in listener.incoming().flatten() {
        let root = root.clone();
        std::thread::spawn(move || {
            let mut stream = stream;
            let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
            let mut buf = [0u8; 4096];
            let Ok(n) = stream.read(&mut buf) else {
                return;
            };
            if n == 0 {
                return;
            }
            let req = String::from_utf8_lossy(&buf[..n]);
            let req_path = req
                .lines()
                .next()
                .and_then(|line| line.split_whitespace().nth(1))
                .unwrap_or("/");
            let clean_path = req_path.split('?').next().unwrap_or("/");
            let decoded = percent_decode(clean_path);
            let rel = decoded.trim_start_matches('/');

            // Prevent path traversal
            if rel.split('/').any(|seg| seg == "..") {
                let _ = stream.write_all(b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\n\r\n");
                return;
            }

            let mut candidate = root.join(rel);
            if candidate.is_dir() {
                candidate = candidate.join("index.html");
            }

            let (status, body, content_type) = if candidate.is_file() {
                let bytes = fs::read(&candidate).unwrap_or_default();
                ("200 OK", bytes, guess_mime(&candidate))
            } else {
                let not_found = fs::read(root.join("404.html"))
                    .unwrap_or_else(|_| b"404 Not Found".to_vec());
                ("404 Not Found", not_found, "text/html; charset=utf-8")
            };

            let header = format!(
                "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(header.as_bytes());
            let _ = stream.write_all(&body);
        });
    }

    Ok(())
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(val) = u8::from_str_radix(hex, 16) {
                    out.push(val);
                    i += 3;
                    continue;
                }
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn guess_mime(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" | "htm" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" => "application/javascript; charset=utf-8",
        "xml" => "application/rss+xml; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "ico" => "image/x-icon",
        "json" => "application/json; charset=utf-8",
        _ => "application/octet-stream",
    }
}
