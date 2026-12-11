// qingcheng-cli (`qc`) — layered documentation query CLI for qingcheng-gui.
//
// Saves tokens for AI agents by exposing progressively-detailed views of the
// API manifest: `list` (names only) -> `explain` (single item) ->
// `example` (full runnable code).
//
// Manifest path is resolved relative to the executable's location: walk up
// from `current_exe()` to find `<project-root>/docs/api-manifest.json`.
// Falls back to `./docs/api-manifest.json` then `../docs/api-manifest.json`
// relative to the current working directory.

use std::collections::HashMap;
use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Deserialize;

// ---------------------------------------------------------------------------
// Manifest model (matches docs/api-manifest.json)
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
struct Manifest {
    version: String,
    framework: String,
    components: Vec<Component>,
    layouts: Vec<Layout>,
    styles: Styles,
    examples: HashMap<String, Example>,
    recipes: HashMap<String, Recipe>,
    #[allow(dead_code)]
    design_principles: serde_json::Value,
    #[allow(dead_code)]
    pitfalls: Vec<String>,
}

#[derive(Deserialize)]
struct Component {
    name: String,
    category: String,
    new_signature: String,
    default_size: String,
    builders: Vec<String>,
    events: Vec<String>,
    note: String,
    example: String,
}

#[derive(Deserialize)]
struct Layout {
    name: String,
    constructor: String,
    builders: Vec<String>,
    note: String,
}

#[derive(Deserialize)]
struct Styles {
    #[allow(dead_code)]
    construction: String,
    presets: Vec<Preset>,
    #[allow(dead_code)]
    colors: serde_json::Value,
}

#[derive(Deserialize)]
struct Preset {
    name: String,
    usage: String,
    desc: String,
}

#[derive(Deserialize)]
struct Example {
    desc: String,
    code: String,
}

#[derive(Deserialize)]
struct Recipe {
    desc: String,
    structure: Vec<String>,
    spacing_rhythm: String,
    content_checklist: Vec<String>,
    anti_patterns: Vec<String>,
    code: String,
}

// ---------------------------------------------------------------------------
// Manifest / project-root resolution
// ---------------------------------------------------------------------------

/// Locate the project root by walking up from the executable's location and
/// looking for `docs/api-manifest.json`. Falls back to cwd-relative paths.
fn find_project_root() -> Option<PathBuf> {
    // 1. Walk up from the executable. `current_exe()` is something like
    //    `<root>/qingcheng-cli/target/(debug|release)/qc(.exe)`, so an
    //    ancestor will be the project root that holds `docs/`.
    if let Ok(exe) = env::current_exe() {
        for ancestor in exe.ancestors() {
            let candidate = ancestor.join("docs").join("api-manifest.json");
            if candidate.exists() {
                return Some(ancestor.to_path_buf());
            }
        }
    }
    // 2. Fallback: relative to cwd.
    if Path::new("docs/api-manifest.json").exists() {
        return Some(PathBuf::from("."));
    }
    if Path::new("../docs/api-manifest.json").exists() {
        return Some(PathBuf::from(".."));
    }
    None
}

fn manifest_path(root: &Path) -> PathBuf {
    root.join("docs").join("api-manifest.json")
}

fn load_manifest() -> Result<Manifest, String> {
    let root = find_project_root()
        .ok_or_else(|| "manifest not found, expected at docs/api-manifest.json".to_string())?;
    let path = manifest_path(&root);
    let data = std::fs::read(&path)
        .map_err(|e| format!("manifest not found, expected at docs/api-manifest.json ({e})"))?;
    serde_json::from_slice(&data).map_err(|e| format!("failed to parse manifest: {e}"))
}

// ---------------------------------------------------------------------------
// Command implementations
// ---------------------------------------------------------------------------

fn cmd_list(category: &str) {
    let manifest = match require_manifest() {
        Some(m) => m,
        None => return,
    };
    match category {
        "components" => {
            for c in &manifest.components {
                println!("{}\t{}\t{}", c.name, c.category, c.note);
            }
        }
        "layouts" => {
            for l in &manifest.layouts {
                println!("{}\t{}", l.name, l.note);
            }
        }
        "styles" => {
            for p in &manifest.styles.presets {
                println!("{}\t{}", p.name, p.desc);
            }
        }
        "examples" => {
            for k in sorted_example_keys(&manifest) {
                let e = &manifest.examples[&k];
                println!("{}\t{}", k, e.desc);
            }
        }
        "recipes" => {
            for k in sorted_recipe_keys(&manifest) {
                let r = &manifest.recipes[&k];
                println!("{}\t{}", k, r.desc);
            }
        }
        "all" | "" => {
            print_categories(&manifest);
        }
        other => {
            eprintln!("unknown category: {other}");
            eprintln!("available categories: components, layouts, styles, examples, all");
            std::process::exit(1);
        }
    }
}

fn cmd_explain(name: &str) {
    if name.is_empty() {
        eprintln!("usage: qc explain <name>");
        eprintln!("try: qc list all");
        std::process::exit(1);
    }
    let manifest = match require_manifest() {
        Some(m) => m,
        None => return,
    };
    let lower = name.to_lowercase();

    if let Some(c) = manifest
        .components
        .iter()
        .find(|c| c.name.to_lowercase() == lower)
    {
        println!("name: {}", c.name);
        println!("category: {}", c.category);
        println!("new: {}", c.new_signature);
        println!("default_size: {}", c.default_size);
        println!("builders:");
        for b in &c.builders {
            println!("  - {b}");
        }
        let events = if c.events.is_empty() {
            "(none)".to_string()
        } else {
            c.events.join(", ")
        };
        println!("events: {events}");
        println!("note: {}", c.note);
        println!("example: {}", c.example);
        return;
    }

    if let Some(l) = manifest
        .layouts
        .iter()
        .find(|l| l.name.to_lowercase() == lower)
    {
        println!("name: {}", l.name);
        println!("constructor: {}", l.constructor);
        println!("builders:");
        for b in &l.builders {
            println!("  - {b}");
        }
        println!("note: {}", l.note);
        return;
    }

    if let Some(p) = manifest
        .styles
        .presets
        .iter()
        .find(|p| p.name.to_lowercase() == lower)
    {
        println!("name: {}", p.name);
        println!("usage: {}", p.usage);
        println!("desc: {}", p.desc);
        return;
    }

    eprintln!("item not found: {name}");
    eprintln!("try: qc list all");
    std::process::exit(1);
}

fn cmd_example(name: &str) {
    if name.is_empty() {
        eprintln!("usage: qc example <name>");
        list_available_examples(&require_manifest());
        std::process::exit(1);
    }
    let manifest = match require_manifest() {
        Some(m) => m,
        None => return,
    };
    let lower = name.to_lowercase();
    if let Some(k) = manifest
        .examples
        .keys()
        .find(|k| k.to_lowercase() == lower)
        .cloned()
    {
        let e = &manifest.examples[&k];
        println!("// {} - {}", k, e.desc);
        println!("{}", e.code);
        return;
    }
    eprintln!("example not found: {name}");
    list_available_examples(&Some(manifest));
    std::process::exit(1);
}

fn cmd_recipe(name: &str) {
    if name.is_empty() {
        eprintln!("usage: qc recipe <name>");
        eprintln!("try: qc list recipes");
        std::process::exit(1);
    }
    let manifest = match require_manifest() {
        Some(m) => m,
        None => return,
    };
    let lower = name.to_lowercase();
    if let Some(k) = manifest
        .recipes
        .keys()
        .find(|k| k.to_lowercase() == lower)
        .cloned()
    {
        let r = &manifest.recipes[&k];
        println!("recipe: {k}");
        println!("desc: {}", r.desc);
        println!();
        println!("structure:");
        for s in &r.structure {
            println!("  {s}");
        }
        println!();
        println!("spacing: {}", r.spacing_rhythm);
        println!();
        println!("content_checklist:");
        for c in &r.content_checklist {
            println!("  - {c}");
        }
        println!();
        println!("anti_patterns:");
        for a in &r.anti_patterns {
            println!("  ! {a}");
        }
        println!();
        println!("code:");
        println!("{}", r.code);
        return;
    }
    eprintln!("recipe not found: {name}");
    eprintln!("try: qc list recipes");
    std::process::exit(1);
}

fn cmd_verify(file: &str) {
    // cwd = parent of the qingcheng-cli dir = project root.
    let root = find_project_root().unwrap_or_else(|| PathBuf::from(".."));
    let target = if file.is_empty() { "<project>" } else { file };
    eprintln!("verifying {} (cwd: {})", target, root.display());

    let output = Command::new("cargo")
        .arg("check")
        .current_dir(&root)
        .output();

    match output {
        Ok(out) => {
            let status = out.status;
            let stdout = String::from_utf8_lossy(&out.stdout);
            let stderr = String::from_utf8_lossy(&out.stderr);

            // cargo emits most diagnostics to stderr; combine for the tail.
            let mut combined: Vec<&str> = Vec::new();
            combined.extend(stdout.lines());
            combined.extend(stderr.lines());

            if status.success() {
                println!("PASS");
            } else {
                println!("FAIL (exit {})", status.code().unwrap_or(-1));
            }

            let tail_len = 20;
            let start = combined.len().saturating_sub(tail_len);
            for line in &combined[start..] {
                println!("{line}");
            }

            if !status.success() {
                std::process::exit(1);
            }
        }
        Err(e) => {
            eprintln!("failed to run cargo check: {e}");
            std::process::exit(1);
        }
    }
}

fn print_help() {
    println!("qc - qingcheng-gui layered documentation query CLI");
    println!();
    println!("usage: qc <command> [args]");
    println!();
    println!("commands:");
    println!("  list <category>   list names only (minimal tokens)");
    println!("                    categories: components, layouts, styles, examples, recipes, all");
    println!("  explain <name>    detailed single-item summary (~200 tokens)");
    println!("  example <name>    full runnable code for the named example");
    println!("  recipe <name>     design recipe for a page type (structure + spacing + code)");
    println!("  verify <file>     run cargo check on the project, report PASS/FAIL");
    println!("  help              show this usage");
    println!();
    println!("省 token 原则: 先 list 扫全貌, 再 explain 深入单项, 最后 example 拿完整代码.");
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn require_manifest() -> Option<Manifest> {
    match load_manifest() {
        Ok(m) => Some(m),
        Err(e) => {
            eprintln!("{e}");
            None
        }
    }
}

fn sorted_example_keys(manifest: &Manifest) -> Vec<String> {
    let mut keys: Vec<String> = manifest.examples.keys().cloned().collect();
    keys.sort();
    keys
}

fn sorted_recipe_keys(manifest: &Manifest) -> Vec<String> {
    let mut keys: Vec<String> = manifest.recipes.keys().cloned().collect();
    keys.sort();
    keys
}

fn print_categories(manifest: &Manifest) {
    println!("framework: {} v{}", manifest.framework, manifest.version);
    println!("categories:");
    println!("  components\t({})", manifest.components.len());
    println!("  layouts\t({})", manifest.layouts.len());
    println!("  styles\t({} presets)", manifest.styles.presets.len());
    println!("  examples\t({})", manifest.examples.len());
    println!("  recipes\t({})", manifest.recipes.len());
    println!("pitfalls: {}", manifest.pitfalls.len());
    println!("use: qc list <category>");
}

fn list_available_examples(manifest: &Option<Manifest>) {
    if let Some(m) = manifest {
        eprintln!("available examples:");
        for k in sorted_example_keys(m) {
            eprintln!("  {k}");
        }
    }
}

// ---------------------------------------------------------------------------
// Entry point
// ---------------------------------------------------------------------------

fn main() {
    let args: Vec<String> = env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("help");

    match cmd {
        "list" => {
            let category = args.get(2).map(|s| s.as_str()).unwrap_or("all");
            cmd_list(category);
        }
        "explain" => {
            let name = args.get(2).map(|s| s.as_str()).unwrap_or("");
            cmd_explain(name);
        }
        "example" => {
            let name = args.get(2).map(|s| s.as_str()).unwrap_or("");
            cmd_example(name);
        }
        "recipe" => {
            let name = args.get(2).map(|s| s.as_str()).unwrap_or("");
            cmd_recipe(name);
        }
        "verify" => {
            let file = args.get(2).map(|s| s.as_str()).unwrap_or("");
            cmd_verify(file);
        }
        "help" | "--help" | "-h" => {
            print_help();
        }
        other => {
            eprintln!("unknown command: {other}");
            print_help();
            std::process::exit(1);
        }
    }
}
