from __future__ import annotations

import shutil
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
UPSTREAM = Path("upstream-openedit")
LEGACY = ROOT / "legacy" / "slint-prototype"

def move_legacy(relative: str) -> None:
    source = ROOT / relative
    if source.is_file():
        target = LEGACY / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.move(str(source), str(target))

# Preserve the original DeftEdit/Slint prototype in this migration branch.
for item in [
    "Cargo.toml", "README.md", "build.rs",
    ".github/workflows/windows.yml",
    "src/main.rs", "src/editor_tools.rs", "src/extra_features.rs",
    "src/language_support.rs", "src/snippets.rs", "ui/main.slint",
]:
    move_legacy(item)

# Copy the upstream Rust workspace, excluding its placeholder icon.
for item in [
    "Cargo.toml", "Cargo.lock", ".gitignore", "README.md",
    "CONTRIBUTING.md", "PLUGINS.md",
    ".github/workflows/ci.yml", ".github/workflows/release.yml",
    "src", "crates", "assets", "packaging",
]:
    src = UPSTREAM / item
    dst = ROOT / item
    if src.is_dir():
        shutil.copytree(src, dst, dirs_exist_ok=True, ignore=shutil.ignore_patterns(".git"))
    elif src.is_file():
        dst.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(src, dst)

placeholder_icon = ROOT / "assets" / "icon.png"
if placeholder_icon.exists():
    placeholder_icon.unlink()

# Apply DeftEdit package names and visible branding while retaining upstream authorship.
renames = [
    ("crates/openedit-core", "crates/deftedit-core"),
    ("crates/openedit-tools", "crates/deftedit-tools"),
    ("crates/openedit-ui", "crates/deftedit-ui"),
    ("assets/openedit.desktop", "assets/deftedit.desktop"),
    ("packaging/flatpak/org.openedit.OpenEdit.yml",
     "packaging/flatpak/org.deftedit.DeftEdit.yml"),
]
for old, new in renames:
    source, target = ROOT / old, ROOT / new
    if source.exists():
        target.parent.mkdir(parents=True, exist_ok=True)
        if target.exists():
            shutil.rmtree(target) if target.is_dir() else target.unlink()
        source.rename(target)

keep_authors = "__DEFTEDIT_KEEP_UPSTREAM_AUTHORS__"
for base in ["Cargo.toml", "Cargo.lock", "README.md", "CONTRIBUTING.md",
             "PLUGINS.md", "src", "crates", "assets", "packaging",
             ".github/workflows/ci.yml", ".github/workflows/release.yml"]:
    path = ROOT / base
    candidates = [path] if path.is_file() else list(path.rglob("*")) if path.exists() else []
    for file in candidates:
        if not file.is_file():
            continue
        try:
            text = file.read_text(encoding="utf-8")
        except (UnicodeDecodeError, OSError):
            continue
        text = text.replace("OpenEdit Contributors", keep_authors)
        text = text.replace("OpenEdit", "DeftEdit").replace("openedit", "deftedit")
        text = text.replace("OPENEDIT", "DEFTEDIT")
        text = text.replace("KevinKickass/DeftEdit", "mohitpant2013-ctrl/DeftEdit")
        text = text.replace("KevinKickass/deftedit", "mohitpant2013-ctrl/DeftEdit")
        text = text.replace("KevinKickass", "mohitpant2013-ctrl")
        text = text.replace(keep_authors, "OpenEdit Contributors")
        file.write_text(text, encoding="utf-8")

manifest = ROOT / "Cargo.toml"
manifest_text = manifest.read_text(encoding="utf-8")
manifest_text = manifest_text.replace(
    '[package]\nname = "deftedit"',
    '[package]\nname = "deftedit"\ndescription = "A lightweight native Rust code and text editor"',
)
manifest.write_text(manifest_text, encoding="utf-8")

# Keep the binary and launcher name aligned with the DeftEdit brand.
main_rs = ROOT / "src" / "main.rs"
if main_rs.exists():
    main_rs.write_text(main_rs.read_text(encoding="utf-8").replace("OpenEdit", "DeftEdit"),
                       encoding="utf-8")

# Upstream manifests declare MIT OR Apache-2.0. Preserve both license texts and attribution.
license_urls = {
    "LICENSE-MIT": "https://raw.githubusercontent.com/spdx/license-list-data/main/text/MIT.txt",
    "LICENSE-APACHE": "https://raw.githubusercontent.com/spdx/license-list-data/main/text/Apache-2.0.txt",
}
for filename, url in license_urls.items():
    with urllib.request.urlopen(url, timeout=30) as response:
        license_text = response.read().decode("utf-8")
    if filename == "LICENSE-MIT":
        license_text = license_text.replace(
            "<year> <copyright holders>", "2026 OpenEdit Contributors"
        )
    (ROOT / filename).write_text(license_text, encoding="utf-8")

(ROOT / "THIRD_PARTY_NOTICES.md").write_text(
    "# Third-party notices\n\n"
    "## OpenEdit\n\n"
    "DeftEdit incorporates and modifies source code from OpenEdit, originally published at "
    "https://github.com/KevinKickass/OpenEdit.\n\n"
    "The upstream workspace manifests declare the license expression MIT OR Apache-2.0 "
    "and list OpenEdit Contributors as authors. The corresponding license texts are "
    "preserved in LICENSE-MIT and LICENSE-APACHE.\n\n"
    "OpenEdit-derived portions remain subject to those upstream license terms. Copyright "
    "and attribution for upstream contributors are not transferred to DeftEdit. DeftEdit "
    "changes include branding, package identifiers, configuration paths, packaging metadata, "
    "and CI workflows.\n\n"
    "DeftEdit-specific changes: https://github.com/mohitpant2013-ctrl/DeftEdit\n",
    encoding="utf-8",
)

(ROOT / "assets" / "deftedit.svg").write_text(
    '<svg xmlns="http://www.w3.org/2000/svg" width="256" height="256" viewBox="0 0 256 256">'
    '<rect x="12" y="12" width="232" height="232" rx="38" fill="#05070b" stroke="#202b3b" stroke-width="4"/>'
    '<path d="M62 58h98a42 42 0 0 1 0 84H96v54H62z" fill="#75e6ff"/>'
    '<path d="M96 58h64a42 42 0 0 1 0 84H96z" fill="#8b7cff"/>'
    '<path d="M96 170h98" stroke="#75e6ff" stroke-width="12" stroke-linecap="round"/>'
    '<circle cx="196" cy="60" r="10" fill="#8b7cff"/></svg>',
    encoding="utf-8",
)

(LEGACY / "README.md").write_text(
    "# Archived Slint prototype\n\n"
    "This folder preserves the original DeftEdit Slint prototype and its feature modules. "
    "The active application is now the Rust/egui-based DeftEdit port.\n",
    encoding="utf-8",
)

(ROOT / ".github" / "workflows" / "ci.yml").write_text(
    "name: DeftEdit CI\n\n"
    "on:\n"
    "  push:\n"
    "    branches: [openedit-port]\n"
    "  pull_request:\n"
    "    branches: [main, openedit-port]\n\n"
    "env:\n"
    "  CARGO_TERM_COLOR: always\n\n"
    "jobs:\n"
    "  windows-release:\n"
    "    name: Windows x64 release build\n"
    "    runs-on: windows-latest\n"
    "    steps:\n"
    "      - uses: actions/checkout@v4\n"
    "      - uses: dtolnay/rust-toolchain@stable\n"
    "      - name: Verify formatting\n"
    "        run: cargo fmt --all -- --check\n"
    "      - name: Build DeftEdit\n"
    "        run: cargo build --release\n"
    "      - name: Run workspace tests\n"
    "        run: cargo test --workspace\n\n"
    "  linux-check:\n"
    "    name: Linux check\n"
    "    runs-on: ubuntu-latest\n"
    "    steps:\n"
    "      - uses: actions/checkout@v4\n"
    "      - uses: dtolnay/rust-toolchain@stable\n"
    "      - name: Install native dependencies\n"
    "        run: sudo apt-get update && sudo apt-get install -y libgtk-3-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev\n"
    "      - name: Verify formatting\n"
    "        run: cargo fmt --all -- --check\n"
    "      - name: Run workspace tests\n"
    "        run: cargo test --workspace\n",
    encoding="utf-8",
)
print("OpenEdit Rust workspace ported and branded as DeftEdit.")
