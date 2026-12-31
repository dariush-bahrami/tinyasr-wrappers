#!/usr/bin/env python3
"""Generate crates/tinyasr-core/data/model_catalog.json from pinned upstream metadata.

Sources:
- HuggingFace TelegramMessenger/TinyASR tree API (exact LFS sizes & SHA-256 digests)
- HuggingFace checkpoints/float32/<pack>/config.json (exact API v10 lang.* codes & architecture)
"""

from __future__ import annotations

import json
import sys
import urllib.request
from concurrent.futures import ThreadPoolExecutor, as_completed
from pathlib import Path

HF_REPO = "TelegramMessenger/TinyASR"
HF_REVISION = "0b8ad96c026b90e3d47e20fa2b3d7b0c87a68239"
RUNTIME_COMMIT = "c2e03f26442ab2e4b9e14c3919a85eede2f86d84"

# Canonical display names and native scripts for API v10 language/variant codes.
LANG_LABELS: dict[str, tuple[str, str]] = {
    "af": ("Afrikaans", "Afrikaans"),
    "am": ("Amharic", "አማርኛ"),
    "ar": ("Arabic", "العربية"),
    "as": ("Assamese", "অসমীয়া"),
    "az": ("Azerbaijani", "Azərbaycan"),
    "ba": ("Bashkir", "Башҡорт"),
    "be": ("Belarusian", "Беларуская"),
    "bg": ("Bulgarian", "Български"),
    "bn": ("Bengali", "বাংলা"),
    "bs": ("Bosnian", "Bosanski"),
    "cs": ("Czech", "Čeština"),
    "da": ("Danish", "Dansk"),
    "de": ("German", "Deutsch"),
    "el": ("Greek", "Ελληνικά"),
    "en": ("English", "English"),
    "es": ("Spanish", "Español"),
    "et": ("Estonian", "Eesti"),
    "fa": ("Persian", "فارسی"),
    "fi": ("Finnish", "Suomi"),
    "fr": ("French", "Français"),
    "gu": ("Gujarati", "ગુજરાતી"),
    "he": ("Hebrew", "עברית"),
    "hi": ("Hindi", "हिन्दी"),
    "hr": ("Croatian", "Hrvatski"),
    "hu": ("Hungarian", "Magyar"),
    "hy": ("Armenian", "Հայերեն"),
    "id": ("Indonesian", "Bahasa Indonesia"),
    "is": ("Icelandic", "Íslenska"),
    "it": ("Italian", "Italiano"),
    "ja": ("Japanese", "日本語"),
    "ka": ("Georgian", "ქართული"),
    "kk": ("Kazakh", "Қазақ"),
    "km": ("Khmer", "ខ្មែរ"),
    "kn": ("Kannada", "ಕನ್ನಡ"),
    "ko": ("Korean", "한국어"),
    "ku": ("Kurdish (Kurmanji)", "Kurmancî"),
    "ku_sorani": ("Kurdish (Sorani)", "سۆرانی"),
    "ky": ("Kyrgyz", "Кыргызча"),
    "lo": ("Lao", "ລາວ"),
    "lt": ("Lithuanian", "Lietuvių"),
    "lv": ("Latvian", "Latviešu"),
    "mk": ("Macedonian", "Македонски"),
    "ml": ("Malayalam", "മലയാളം"),
    "mn": ("Mongolian", "Монгол"),
    "mr": ("Marathi", "मराठी"),
    "ms": ("Malay", "Bahasa Melayu"),
    "my": ("Burmese", "မြန်မာ"),
    "nb": ("Norwegian (Bokmål)", "Norsk bokmål"),
    "nl": ("Dutch", "Nederlands"),
    "nn": ("Norwegian (Nynorsk)", "Norsk nynorsk"),
    "no": ("Norwegian", "Norsk"),
    "or": ("Odia", "ଓଡ଼ିଆ"),
    "pa": ("Punjabi", "ਪੰਜਾਬੀ"),
    "pl": ("Polish", "Polski"),
    "pt": ("Portuguese", "Português"),
    "ro": ("Romanian", "Română"),
    "ru": ("Russian", "Русский"),
    "si": ("Sinhala", "සිංහල"),
    "sk": ("Slovak", "Slovenčina"),
    "sl": ("Slovenian", "Slovenščina"),
    "sq": ("Albanian", "Shqip"),
    "sr": ("Serbian (Cyrillic)", "Српски"),
    "sr_latn": ("Serbian (Latin)", "Srpski"),
    "sv": ("Swedish", "Svenska"),
    "ta": ("Tamil", "தமிழ்"),
    "te": ("Telugu", "తెలుగు"),
    "tg": ("Tajik", "Тоҷикӣ"),
    "th": ("Thai", "ไทย"),
    "tk": ("Turkmen", "Türkmençe"),
    "tr": ("Turkish", "Türkçe"),
    "tt": ("Tatar", "Татарча"),
    "uk": ("Ukrainian", "Українська"),
    "ur": ("Urdu", "اردو"),
    "uz": ("Uzbek (Latin)", "Oʻzbek"),
    "uz_cyrl": ("Uzbek (Cyrillic)", "Ўзбек"),
    "vi": ("Vietnamese", "Tiếng Việt"),
    "yue": ("Cantonese", "粵語"),
    "zh": ("Chinese (Simplified)", "简体中文"),
    "zh_hans": ("Chinese (Simplified)", "简体中文"),
    "zh_hant": ("Chinese (Traditional)", "繁體中文"),
    "zh-cn": ("Chinese (Simplified)", "简体中文"),
    "zh-tw": ("Chinese (Traditional)", "繁體中文"),
    "zh-hans": ("Chinese (Simplified)", "简体中文"),
    "zh-hant": ("Chinese (Traditional)", "繁體中文"),
    "ar-DZ": ("Arabic (Algerian)", "العربية (الجزائر)"),
    "ar-EG": ("Arabic (Egyptian)", "العربية (مصر)"),
    "ar-Gulf": ("Arabic (Gulf)", "العربية (الخليج)"),
    "ar-IQ": ("Arabic (Iraqi)", "العربية (العراق)"),
    "ar-LY": ("Arabic (Libyan)", "العربية (ليبيا)"),
    "ar-Levantine": ("Arabic (Levantine)", "العربية (الشام)"),
    "ar-MA": ("Arabic (Moroccan)", "العربية (المغرب)"),
    "ar-MR": ("Arabic (Mauritanian)", "العربية (موريتانيا)"),
    "ar-SD": ("Arabic (Sudanese)", "العربية (السودان)"),
    "ar-TN": ("Arabic (Tunisian)", "العربية (تونس)"),
    "ar-YE": ("Arabic (Yemeni)", "العربية (اليمن)"),
    "hi-Deva": ("Hindi (Devanagari)", "हिन्दी (देवनागरी)"),
    "ja-Hira": ("Japanese (Hiragana)", "日本語 (ひらがな)"),
    "ja-Kana": ("Japanese (Katakana)", "日本語 (カタカナ)"),
    "ku-Kurmanji": ("Kurdish (Kurmanji)", "Kurdî (Kurmancî)"),
    "ku-Sorani": ("Kurdish (Sorani)", "کوردی (سۆرانی)"),
    "mr-Deva": ("Marathi (Devanagari)", "मराठी (देवनागरी)"),
    "no-Bokmål": ("Norwegian (Bokmål)", "Norsk bokmål"),
    "no-Nynorsk": ("Norwegian (Nynorsk)", "Norsk nynorsk"),
    "uz-Cyrl": ("Uzbek (Cyrillic)", "Ўзбек (Кирилл)"),
    "uz-Latin-Russian": ("Uzbek (Latin + Russian)", "Oʻzbek (Lotin + Rus)"),
    "uz-Latn": ("Uzbek (Latin)", "Oʻzbek (Lotin)"),
    "zh-Hans": ("Chinese (Simplified)", "简体中文"),
    "zh-Hant": ("Chinese (Traditional)", "繁體中文"),
}


def fetch_json(url: str) -> object:
    req = urllib.request.Request(url, headers={"User-Agent": "tinyasr-catalog-generator/1.0"})
    with urllib.request.urlopen(req, timeout=30) as resp:
        return json.loads(resp.read().decode("utf-8"))


def fetch_pack_config(pack_id: str) -> tuple[str, str | None, list[str]]:
    url = f"https://huggingface.co/{HF_REPO}/resolve/{HF_REVISION}/checkpoints/float32/{pack_id}/config.json"
    cfg = fetch_json(url)
    assert isinstance(cfg, dict)
    arch_raw = cfg.get("architecture")
    if isinstance(arch_raw, str):
        arch = "Zipformer" if arch_raw.lower() == "zipformer" else "Zapformer" if arch_raw.lower() == "zapformer" else arch_raw
    else:
        arch = None

    text_cfg = cfg.get("text_config")
    langs: list[tuple[int, str]] = []
    if isinstance(text_cfg, dict):
        for k, v in text_cfg.items():
            if k.startswith("lang.") and k.count(".") == 1 and isinstance(v, str):
                idx = int(k.split(".", 1)[1])
                langs.append((idx, v))
        langs.sort(key=lambda item: item[0])
    codes = [code for _, code in langs]
    if not codes:
        # Fallback if a config omits lang.* keys: derive from pack_id slug
        codes = pack_id.split("-")
    return pack_id, arch, codes


def label_for(code: str) -> dict[str, str]:
    if code in LANG_LABELS:
        name, native = LANG_LABELS[code]
    else:
        name = code
        native = code
    return {"code": code, "name": name, "native_name": native}


def main() -> int:
    tree_url = f"https://huggingface.co/api/models/{HF_REPO}/tree/{HF_REVISION}?recursive=true"
    tree = fetch_json(tree_url)
    assert isinstance(tree, list)

    model_entries = {}
    for item in tree:
        path = item.get("path", "")
        if not path.startswith("models/"):
            continue
        name = path[len("models/") :]
        if name.endswith(".tzf.gz") or name == "silero_vad.onnx.gz":
            lfs = item.get("lfs") or {}
            sha = lfs.get("oid", "")
            size = item.get("size", 0)
            if len(sha) != 64:
                raise RuntimeError(f"Missing LFS sha256 for {path}: {lfs}")
            model_entries[name] = {
                "filename": name,
                "size": int(size),
                "sha256": sha.lower(),
            }

    asr_names = sorted(n for n in model_entries if n.endswith(".tzf.gz"))
    if len(asr_names) != 38:
        print(f"Warning: expected 38 .tzf.gz packs, found {len(asr_names)}", file=sys.stderr)
    if "silero_vad.onnx.gz" not in model_entries:
        raise RuntimeError("silero_vad.onnx.gz not found in HF tree")

    pack_ids = [n[: -len(".tzf.gz")] for n in asr_names]
    configs: dict[str, tuple[str | None, list[str]]] = {}
    with ThreadPoolExecutor(max_workers=8) as ex:
        futs = {ex.submit(fetch_pack_config, pid): pid for pid in pack_ids}
        for fut in as_completed(futs):
            pid, arch, codes = fut.result()
            configs[pid] = (arch, codes)

    assets = []
    # Shared required VAD asset first
    vad = model_entries["silero_vad.onnx.gz"]
    assets.append(
        {
            "id": "silero_vad",
            "kind": "vad",
            "filename": vad["filename"],
            "installed_filename": "silero_vad.onnx",
            "url": f"https://huggingface.co/{HF_REPO}/resolve/{HF_REVISION}/models/{vad['filename']}",
            "compressed_bytes": vad["size"],
            "sha256": vad["sha256"],
            "architecture": "Silero VAD",
            "languages": [],
        }
    )

    unknown_codes: set[str] = set()
    for name in asr_names:
        pid = name[: -len(".tzf.gz")]
        entry = model_entries[name]
        arch, codes = configs[pid]
        for c in codes:
            if c not in LANG_LABELS:
                unknown_codes.add(c)
        assets.append(
            {
                "id": pid,
                "kind": "asr",
                "filename": entry["filename"],
                "installed_filename": f"{pid}.tzf",
                "url": f"https://huggingface.co/{HF_REPO}/resolve/{HF_REVISION}/models/{entry['filename']}",
                "compressed_bytes": entry["size"],
                "sha256": entry["sha256"],
                "architecture": arch,
                "languages": [label_for(c) for c in codes],
            }
        )

    out_path = Path(__file__).resolve().parent.parent / "crates" / "tinyasr-core" / "data" / "model_catalog.json"
    out_path.parent.mkdir(parents=True, exist_ok=True)
    catalog = {
        "catalog_version": 1,
        "source_repo": HF_REPO,
        "source_revision": HF_REVISION,
        "runtime_commit": RUNTIME_COMMIT,
        "assets": assets,
    }
    out_path.write_text(json.dumps(catalog, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"Wrote {out_path} ({len(assets)} assets: {len(asr_names)} ASR + 1 VAD)")
    if unknown_codes:
        print(f"UNKNOWN_CODES: {sorted(unknown_codes)}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
