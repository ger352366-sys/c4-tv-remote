#!/usr/bin/env python3
import base64
import hashlib
import os
import shutil
import subprocess
import sys
import zipfile

ROOT_DIR = "/data/user/0/ai.antigem/files/home/projects/c4_tv_remote"
AND_DIR = os.path.join(ROOT_DIR, "android")
WORK_DIR = os.path.join(os.environ.get("TMPDIR", "/data/user/0/ai.antigem/files/usr/tmp"), "c4_tv_remote_build")
OUT_APK_LOCAL = os.path.join(ROOT_DIR, "C4_TV_Remote.apk")
OUT_APK_SDCARD = "/sdcard/Download/C4_TV_Remote.apk"
SIGN_TOOL_DIR = "/data/user/0/ai.antigem/files/home/projects/sign_apk_tool"
FRAMEWORK_JAR = "/system/framework/framework.jar"
FRAMEWORK_RES = "/system/framework/framework-res.apk"


def run_cmd(cmd, cwd=None, env=None):
    cur_env = os.environ.copy()
    if env:
        cur_env.update(env)
    res = subprocess.run(cmd, shell=True, cwd=cwd, env=cur_env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    if res.returncode != 0:
        print(f"[-] Command failed: {cmd}")
        if res.stdout:
            print(res.stdout)
        if res.stderr:
            print(res.stderr)
        sys.exit(1)
    return res.stdout


def main():
    print("[1/7] Running Rust unit tests (cargo test)...")
    test_out = run_cmd("cargo test", cwd=ROOT_DIR)
    for line in test_out.splitlines():
        if "test result:" in line or "running " in line:
            print("     ", line)

    print("[2/7] Building Rust ARM64 cdylib (cargo build --release)...")
    run_cmd("cargo build --release", cwd=ROOT_DIR)
    so_src = os.path.join(ROOT_DIR, "target/aarch64-linux-android/release/libc4_remote.so")
    if not os.path.exists(so_src):
        print(f"[-] Missing compiled .so at {so_src}")
        sys.exit(1)
    print(f"      libc4_remote.so: {os.path.getsize(so_src)} bytes")

    shutil.rmtree(WORK_DIR, ignore_errors=True)
    os.makedirs(f"{WORK_DIR}/classes", exist_ok=True)
    os.makedirs(f"{WORK_DIR}/meta", exist_ok=True)
    os.makedirs(f"{WORK_DIR}/lib/arm64-v8a", exist_ok=True)
    shutil.copy(so_src, f"{WORK_DIR}/lib/arm64-v8a/libc4_remote.so")

    java_files = [
        f"{AND_DIR}/src/com/c4/tvremote/SslBridge.java",
        f"{AND_DIR}/src/com/c4/tvremote/AtlasBuilder.java",
        f"{AND_DIR}/src/com/c4/tvremote/MainActivity.java",
    ]
    print("[3/7] Compiling Java shell with ecj (-source 1.7 -target 1.7)...")
    run_cmd(f"ecj -source 1.7 -target 1.7 -cp {FRAMEWORK_JAR} -d {WORK_DIR}/classes " + " ".join(java_files))

    print("[4/7] Converting .class -> classes.dex via dx...")
    run_cmd(f"dx --dex --output={WORK_DIR}/classes.dex {WORK_DIR}/classes")

    print("[5/7] Packaging AndroidManifest, classes.dex, and lib/arm64-v8a/libc4_remote.so...")
    unaligned_apk = f"{WORK_DIR}/unaligned.apk"
    run_cmd(f"aapt package -v -f -M {AND_DIR}/AndroidManifest.xml -I {FRAMEWORK_RES} -F {unaligned_apk}")
    run_cmd("aapt add unaligned.apk classes.dex lib/arm64-v8a/libc4_remote.so", cwd=WORK_DIR)

    print("[6/7] Signing APK (v1 + v2 + v3 + 4-byte zipalign)...")
    key_pem = f"{WORK_DIR}/key.pem"
    cert_pem = f"{WORK_DIR}/cert.pem"
    run_cmd(f'openssl req -x509 -newkey rsa:2048 -nodes -keyout {key_pem} -out {cert_pem} -days 10000 -subj "/CN=C4 TV Remote"')

    v1_apk = f"{WORK_DIR}/v1.apk"
    shutil.copy(unaligned_apk, v1_apk)

    manifest_lines = ["Manifest-Version: 1.0", "Created-By: 1.0 (Android)"]
    with zipfile.ZipFile(v1_apk, "r") as z:
        for name in sorted(z.namelist()):
            data = z.read(name)
            sha1 = base64.b64encode(hashlib.sha1(data).digest()).decode("ascii")
            manifest_lines.extend(["", f"Name: {name}", f"SHA1-Digest: {sha1}"])
    manifest_content = "\r\n".join(manifest_lines) + "\r\n"
    with open(f"{WORK_DIR}/meta/MANIFEST.MF", "wb") as f:
        f.write(manifest_content.encode("utf-8"))

    sf_lines = [
        "Signature-Version: 1.0",
        "Created-By: 1.0 (Android)",
        f"SHA1-Digest-Manifest: {base64.b64encode(hashlib.sha1(manifest_content.encode('utf-8')).digest()).decode('ascii')}",
    ]
    for sec in manifest_content.split("\r\n\r\n"):
        if not sec.strip() or not sec.startswith("Name: "):
            continue
        sec_bytes = (sec + "\r\n\r\n").encode("utf-8")
        name_line = sec.split("\r\n")[0]
        sf_lines.extend(["", name_line, f"SHA1-Digest: {base64.b64encode(hashlib.sha1(sec_bytes).digest()).decode('ascii')}"])
    sf_content = "\r\n".join(sf_lines) + "\r\n"
    with open(f"{WORK_DIR}/meta/CERT.SF", "wb") as f:
        f.write(sf_content.encode("utf-8"))

    run_cmd(
        f"openssl cms -sign -nodetach -in {WORK_DIR}/meta/CERT.SF "
        f"-signer {cert_pem} -inkey {key_pem} -outform DER -out {WORK_DIR}/meta/CERT.RSA"
    )
    with zipfile.ZipFile(v1_apk, "a") as z:
        z.write(f"{WORK_DIR}/meta/MANIFEST.MF", "META-INF/MANIFEST.MF")
        z.write(f"{WORK_DIR}/meta/CERT.SF", "META-INF/CERT.SF")
        z.write(f"{WORK_DIR}/meta/CERT.RSA", "META-INF/CERT.RSA")

    final_apk = f"{WORK_DIR}/final.apk"
    run_cmd(
        f"python3 -m sign_apk.cli sign --v2 --v3 --key {key_pem} --cert {cert_pem} {v1_apk} {final_apk}",
        env={"PYTHONPATH": SIGN_TOOL_DIR},
    )
    verify_out = run_cmd(f"python3 -m sign_apk.cli verify {final_apk}", env={"PYTHONPATH": SIGN_TOOL_DIR})
    print(f"      Verify: {verify_out.strip()}")
    run_cmd(f"zipalign -c -v 4 {final_apk}")
    print("      Zipalign: OK (4-byte aligned)")

    print("[7/7] Deploying APK...")
    shutil.copy(final_apk, OUT_APK_LOCAL)
    print(f"      Local : {OUT_APK_LOCAL} ({os.path.getsize(OUT_APK_LOCAL)} bytes)")
    try:
        os.makedirs("/sdcard/Download", exist_ok=True)
        shutil.copy(final_apk, OUT_APK_SDCARD)
        print(f"      SDCard: {OUT_APK_SDCARD}")
    except Exception as e:
        print(f"      SDCard copy skipped: {e}")
    print("[+] BUILD COMPLETE")


if __name__ == "__main__":
    main()
