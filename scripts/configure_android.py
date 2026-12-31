#!/usr/bin/env python3
"""Configure the Tauri v2 generated Android project for TinyASR.

Runs right after `npx tauri android init --ci` so we do not have to commit
generated Gradle boilerplate while keeping manifest permissions and the
Kotlin WebView bridge reproducible and strictly scoped.
"""

from __future__ import annotations

import pathlib
import re
import sys
import xml.etree.ElementTree as ET

ANDROID_NS = "http://schemas.android.com/apk/res/android"
ET.register_namespace("android", ANDROID_NS)

DEFAULT_ANDROID_DIR = pathlib.Path("apps/desktop/src-tauri/gen/android")
PACKAGE_NAME = "com.tinyasr.desktop"
PACKAGE_PATH = pathlib.Path(*PACKAGE_NAME.split("."))

REQUIRED_PERMISSIONS = (
    "android.permission.INTERNET",
    "android.permission.RECORD_AUDIO",
    "android.permission.MODIFY_AUDIO_SETTINGS",
)

BRIDGE_KOTLIN = r"""package com.tinyasr.desktop

import android.Manifest
import android.content.pm.PackageManager
import android.net.Uri
import android.provider.OpenableColumns
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.core.app.ActivityCompat
import androidx.core.content.ContextCompat
import org.json.JSONObject
import java.io.File
import java.util.UUID

class TinyAsrBridge(
  private val activity: MainActivity,
  private val webView: WebView,
) {
  companion object {
    const val MIC_PERMISSION_REQUEST_CODE = 1001
  }

  private val inputCacheRoot: File
    get() = File(activity.cacheDir, "tinyasr-input")

  @JavascriptInterface
  fun hasRecordAudioPermission(): Boolean {
    return ContextCompat.checkSelfPermission(
      activity,
      Manifest.permission.RECORD_AUDIO,
    ) == PackageManager.PERMISSION_GRANTED
  }

  @JavascriptInterface
  fun requestRecordAudioPermission() {
    if (hasRecordAudioPermission()) {
      dispatchMicPermissionResult(true)
      return
    }
    activity.runOnUiThread {
      ActivityCompat.requestPermissions(
        activity,
        arrayOf(Manifest.permission.RECORD_AUDIO),
        MIC_PERMISSION_REQUEST_CODE,
      )
    }
  }

  fun handlePermissionResult(requestCode: Int, grantResults: IntArray) {
    if (requestCode != MIC_PERMISSION_REQUEST_CODE) {
      return
    }
    val granted =
      grantResults.isNotEmpty() && grantResults[0] == PackageManager.PERMISSION_GRANTED
    dispatchMicPermissionResult(granted)
  }

  private fun dispatchMicPermissionResult(granted: Boolean) {
    val js = "window.__tinyasrMicPermissionResult && window.__tinyasrMicPermissionResult($granted);"
    activity.runOnUiThread {
      webView.evaluateJavascript(js, null)
    }
  }

  @JavascriptInterface
  fun copyContentUriToCache(uriString: String): String {
    val result = JSONObject()
    return try {
      val uri = Uri.parse(uriString)
      val displayName = resolveDisplayName(uri) ?: "audio.m4a"
      val safeName = sanitizeFileName(displayName)
      val jobDir = File(inputCacheRoot, UUID.randomUUID().toString())
      if (!jobDir.mkdirs() && !jobDir.isDirectory) {
        error("Could not create temporary input directory")
      }
      val dest = File(jobDir, safeName)
      val inputStream = activity.contentResolver.openInputStream(uri)
        ?: error("Could not open selected audio file")
      inputStream.use { input ->
        dest.outputStream().use { output ->
          input.copyTo(output, bufferSize = 64 * 1024)
        }
      }
      result.put("path", dest.absolutePath)
      result.put("displayName", safeName)
      result.toString()
    } catch (t: Throwable) {
      result.put("error", t.message ?: "Failed to read selected audio file")
      result.toString()
    }
  }

  @JavascriptInterface
  fun deleteCachedFile(path: String): Boolean {
    return try {
      val root = inputCacheRoot.canonicalFile
      val target = File(path).canonicalFile
      if (!target.path.startsWith(root.path + File.separator)) {
        return false
      }
      val deleted = target.delete()
      val parent = target.parentFile
      if (parent != null && parent != root && parent.listFiles()?.isEmpty() == true) {
        parent.delete()
      }
      deleted
    } catch (_: Throwable) {
      false
    }
  }

  @JavascriptInterface
  fun writeContentUri(uriString: String, content: String): String {
    return try {
      val uri = Uri.parse(uriString)
      val outputStream = activity.contentResolver.openOutputStream(uri, "wt")
        ?: error("Could not open destination file for writing")
      outputStream.use { output ->
        output.write(content.toByteArray(Charsets.UTF_8))
        output.flush()
      }
      "ok"
    } catch (t: Throwable) {
      "error: ${t.message ?: "Failed to save transcript"}"
    }
  }

  private fun resolveDisplayName(uri: Uri): String? {
    activity.contentResolver.query(
      uri,
      arrayOf(OpenableColumns.DISPLAY_NAME),
      null,
      null,
      null,
    )?.use { cursor ->
      if (cursor.moveToFirst()) {
        val index = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME)
        if (index >= 0) {
          val value = cursor.getString(index)
          if (!value.isNullOrBlank()) {
            return value
          }
        }
      }
    }
    return uri.lastPathSegment?.substringAfterLast('/')?.takeIf { it.isNotBlank() }
  }

  private fun sanitizeFileName(raw: String): String {
    val base = raw.substringAfterLast('/').substringAfterLast('\\').trim()
    val cleaned = base.replace(Regex("[^A-Za-z0-9._()\\-\\u0600-\\u06FF ]"), "_")
    return if (cleaned.isBlank() || cleaned == "." || cleaned == "..") "audio.m4a" else cleaned
  }
}
"""


def patch_manifest(manifest_path: pathlib.Path) -> None:
    if not manifest_path.is_file():
        raise FileNotFoundError(f"AndroidManifest.xml not found at {manifest_path}")

    tree = ET.parse(manifest_path)
    root = tree.getroot()
    name_attr = f"{{{ANDROID_NS}}}name"
    required_attr = f"{{{ANDROID_NS}}}required"

    existing_permissions = {
        el.attrib.get(name_attr) for el in root.findall("uses-permission")
    }
    insert_index = 0
    for perm in REQUIRED_PERMISSIONS:
        if perm not in existing_permissions:
            el = ET.Element("uses-permission", {name_attr: perm})
            root.insert(insert_index, el)
            insert_index += 1

    existing_features = {
        el.attrib.get(name_attr) for el in root.findall("uses-feature")
    }
    mic_feature = "android.hardware.microphone"
    if mic_feature not in existing_features:
        el = ET.Element(
            "uses-feature",
            {name_attr: mic_feature, required_attr: "false"},
        )
        root.insert(insert_index, el)

    ET.indent(tree, space="  ")
    tree.write(manifest_path, encoding="utf-8", xml_declaration=True)


def write_bridge(java_pkg_dir: pathlib.Path) -> pathlib.Path:
    java_pkg_dir.mkdir(parents=True, exist_ok=True)
    bridge_path = java_pkg_dir / "TinyAsrBridge.kt"
    bridge_path.write_text(BRIDGE_KOTLIN, encoding="utf-8")
    return bridge_path


def patch_main_activity(main_activity_path: pathlib.Path) -> None:
    if not main_activity_path.is_file():
        raise FileNotFoundError(f"MainActivity.kt not found at {main_activity_path}")

    src = main_activity_path.read_text(encoding="utf-8")
    if "TinyAsrBridge" in src:
        return

    imports_to_add = [
        "import android.webkit.WebView",
    ]
    package_match = re.search(r"^package\s+[^\n]+\n", src, flags=re.MULTILINE)
    if package_match:
        insert_pos = package_match.end()
        missing = [imp for imp in imports_to_add if imp not in src]
        if missing:
            src = src[:insert_pos] + "\n" + "\n".join(missing) + "\n" + src[insert_pos:]

    injected_methods = """
  private var tinyAsrBridge: TinyAsrBridge? = null

  override fun onWebViewCreate(webView: WebView) {
    super.onWebViewCreate(webView)
    val bridge = TinyAsrBridge(this, webView)
    tinyAsrBridge = bridge
    webView.addJavascriptInterface(bridge, "TinyAsrAndroid")
  }

  override fun onRequestPermissionsResult(
    requestCode: Int,
    permissions: Array<out String>,
    grantResults: IntArray,
  ) {
    super.onRequestPermissionsResult(requestCode, permissions, grantResults)
    tinyAsrBridge?.handlePermissionResult(requestCode, grantResults)
  }
"""

    class_match = re.search(r"class\s+MainActivity\s*:\s*TauriActivity\(\)", src)
    if not class_match:
        raise RuntimeError(f"Could not find `class MainActivity : TauriActivity()` in {main_activity_path}")

    after_header = src[class_match.end():]
    brace_offset = after_header.find("{")
    if brace_offset == -1:
        # Handle single-line `class MainActivity : TauriActivity()` with no body.
        src = (
            src[: class_match.end()]
            + " {"
            + injected_methods
            + "}\n"
            + src[class_match.end() :]
        )
    else:
        insert_at = class_match.end() + brace_offset + 1
        src = src[:insert_at] + injected_methods + src[insert_at:]

    main_activity_path.write_text(src, encoding="utf-8")


def main(argv: list[str]) -> int:
    android_dir = pathlib.Path(argv[1]) if len(argv) > 1 else DEFAULT_ANDROID_DIR
    manifest_path = android_dir / "app" / "src" / "main" / "AndroidManifest.xml"
    java_pkg_dir = android_dir / "app" / "src" / "main" / "java" / PACKAGE_PATH
    main_activity_path = java_pkg_dir / "MainActivity.kt"

    patch_manifest(manifest_path)
    bridge_path = write_bridge(java_pkg_dir)
    patch_main_activity(main_activity_path)

    print(f"Patched manifest: {manifest_path}")
    print(f"Wrote bridge:     {bridge_path}")
    print(f"Patched activity: {main_activity_path}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
