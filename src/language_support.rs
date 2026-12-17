use std::path::Path;

pub const LANGUAGE_COUNT: usize = 81;

static LANGUAGES: &[(&str, &[&str])] = &[
    ("Python", &["py", "pyw"]),
    ("Java", &["java"]),
    ("C", &["c", "h"]),
    ("C++", &["cpp", "cc", "cxx", "hpp", "hxx"]),
    ("C#", &["cs"]),
    ("Rust", &["rs"]),
    ("Go", &["go"]),
    ("JavaScript", &["js", "mjs", "cjs"]),
    ("TypeScript", &["ts", "mts", "cts"]),
    ("JSX", &["jsx"]),
    ("TSX", &["tsx"]),
    ("Shell", &["sh", "bash"]),
    ("PowerShell", &["ps1", "psm1"]),
    ("Ruby", &["rb"]),
    ("PHP", &["php"]),
    ("Swift", &["swift"]),
    ("Kotlin", &["kt", "kts"]),
    ("Scala", &["scala", "sc"]),
    ("Dart", &["dart"]),
    ("Lua", &["lua"]),
    ("Perl", &["pl", "pm"]),
    ("R", &["r"]),
    ("Julia", &["jl"]),
    ("Haskell", &["hs", "lhs"]),
    ("OCaml", &["ml", "mli"]),
    ("F#", &["fs", "fsx"]),
    ("Elixir", &["ex", "exs"]),
    ("Erlang", &["erl", "hrl"]),
    ("Clojure", &["clj", "cljs", "cljc"]),
    ("Groovy", &["groovy", "gvy"]),
    ("Objective-C", &["m", "mm"]),
    ("Assembly", &["asm", "s"]),
    ("Zig", &["zig"]),
    ("Nim", &["nim"]),
    ("Crystal", &["cr"]),
    ("Fortran", &["f", "f90", "f95"]),
    ("COBOL", &["cob", "cbl"]),
    ("Pascal", &["pas", "pp"]),
    ("Ada", &["ada", "adb", "ads"]),
    ("VHDL", &["vhd", "vhdl"]),
    ("Verilog", &["v", "sv"]),
    ("SQL", &["sql"]),
    ("HTML", &["html", "htm"]),
    ("CSS", &["css"]),
    ("SCSS", &["scss"]),
    ("Less", &["less"]),
    ("JSON", &["json"]),
    ("JSONC", &["jsonc"]),
    ("XML", &["xml"]),
    ("YAML", &["yaml", "yml"]),
    ("TOML", &["toml"]),
    ("INI", &["ini", "cfg"]),
    ("Markdown", &["md", "markdown"]),
    ("LaTeX", &["tex"]),
    ("Makefile", &["mk"]),
    ("Dockerfile", &["dockerfile"]),
    ("Terraform", &["tf", "tfvars"]),
    ("HCL", &["hcl"]),
    ("Nix", &["nix"]),
    ("Protocol Buffers", &["proto"]),
    ("GraphQL", &["graphql", "gql"]),
    ("Vue", &["vue"]),
    ("Svelte", &["svelte"]),
    ("Astro", &["astro"]),
    ("GLSL", &["vert", "frag", "glsl"]),
    ("HLSL", &["hlsl"]),
    ("WGSL", &["wgsl"]),
    ("CUDA", &["cu", "cuh"]),
    ("OpenCL", &["cl"]),
    ("Solidity", &["sol"]),
    ("Move", &["move"]),
    ("Cairo", &["cairo"]),
    ("CMake", &["cmake"]),
    ("Meson", &["meson"]),
    ("Batch", &["bat", "cmd"]),
    ("Diff", &["diff", "patch"]),
    ("CSV", &["csv"]),
    ("Lisp", &["lisp", "l"]),
    ("Scheme", &["scm"]),
    ("WebAssembly Text", &["wat"]),
    ("GDScript", &["gd"]),
];

pub fn language_for_path(path: &Path) -> &'static str {
    let file_name = path.file_name().and_then(|v| v.to_str()).unwrap_or("");
    let lower_name = file_name.to_ascii_lowercase();
    if lower_name == "makefile" || lower_name == "gnumakefile" { return "Makefile"; }
    if lower_name == "dockerfile" || lower_name.starts_with("dockerfile.") { return "Dockerfile"; }
    let ext = path.extension().and_then(|v| v.to_str()).unwrap_or("").to_ascii_lowercase();
    LANGUAGES.iter().find_map(|(name, extensions)| extensions.iter().any(|candidate| *candidate == ext).then_some(*name)).unwrap_or("Plain Text")
}

pub fn completion_candidates(language: &str, prefix: &str) -> Vec<String> {
    let mut words = crate::snippets::keywords(language).split_whitespace().map(str::to_string).collect::<Vec<_>>();
    let builtins = match language {
        "Python" => "print len range enumerate zip map filter sum min max abs str int float list dict set tuple open input isinstance issubclass super self None True False",
        "Java" => "String System Math Integer Double Boolean Object ArrayList HashMap HashSet List Map Set Optional Scanner println print main toString equals hashCode",
        "C" => "printf scanf puts putchar getchar malloc calloc realloc free memcpy memset strlen strcmp strcpy fopen fclose fread fwrite sizeof NULL EOF",
        "Rust" => "println! print! format! vec! Some None Ok Err Result Option String Vec HashMap HashSet Box Rc Arc Mutex unwrap expect map and_then unwrap_or iter into_iter collect push pop clone borrow match",
        "Shell" => "echo printf read cd pwd ls grep sed awk find xargs cat mkdir rm cp mv chmod chown test source export local readonly declare set shift trap wait",
        _ => "",
    };
    words.extend(builtins.split_whitespace().map(str::to_string));
    words.sort();
    words.dedup();
    words.into_iter().filter(|word| word.starts_with(prefix) && word != prefix).take(8).collect()
}
