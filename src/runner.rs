use std::{fs, io::{self, Cursor}, path::{Path, PathBuf}, process::{Child, Command, Stdio}};

pub const ARCHIVE: &str = "Вшито в APK (64-bit Engine)";

static EMBEDDED_ARCHIVE: &[u8] = include_bytes!("../assets/purowin-runtime.tar.gz");

const SCRIPT: &str = r#"rm -f /tmp/.X0-lock /tmp/.X11-unix/X0; mkdir -p /tmp/fb
Xvfb :0 -screen 0 $RES -fbdir /tmp/fb -nolisten tcp -ac &
sleep 2
exec box64 /opt/wine/bin/wine64 "$@""#;

pub fn installed(data: &Path) -> bool {
    data.join("runtime/.ready").exists()
}

#[cfg(unix)]
fn chmod_recursive(dir: &Path, mode: &fs::Permissions) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                chmod_recursive(&p, mode);
            } else if p.is_file() {
                let _ = fs::set_permissions(&p, mode.clone());
            }
        }
    }
}

pub fn install(data: &Path) -> io::Result<()> {
    let dir = data.join("runtime");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("tmp"))?;

    let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(Cursor::new(EMBEDDED_ARCHIVE)));
    tar.set_preserve_permissions(false);
    tar.set_unpack_xattrs(false);

    for entry in tar.entries()? {
        let mut entry = entry?;
        if entry.header().entry_type().is_hard_link() {
            continue;
        }
        let _ = entry.unpack_in(&dir);
    }

    fs::create_dir_all(dir.join("rootfs/dev/shm"))?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::Permissions::from_mode(0o755);
        for bin in ["proot", "loader", "libtalloc.so.2", "libtalloc.so"] {
            let p = dir.join(bin);
            if p.exists() {
                let _ = fs::set_permissions(&p, mode.clone());
            }
        }
        for sub in ["rootfs/bin", "rootfs/usr/bin", "rootfs/usr/local/bin", "rootfs/opt/wine"] {
            chmod_recursive(&dir.join(sub), &mode);
        }
    }

    fs::write(dir.join(".ready"), "")
}

pub fn launch(data: &Path, app: &Path, size: (usize, usize)) -> io::Result<Child> {
    let rt: PathBuf = data.join("runtime");
    let log = fs::File::create(data.join("wine.log"))?;
    fs::create_dir_all(rt.join("rootfs/tmp"))?;
    let _ = fs::remove_file(rt.join("rootfs/tmp/fb/Xvfb_screen0"));

    let mut cmd = Command::new(rt.join("proot"));
    cmd.env("PROOT_LOADER", rt.join("loader"))
        .env("PROOT_TMP_DIR", rt.join("tmp"))
        .env("LD_LIBRARY_PATH", &rt)
        .args(["--kill-on-exit", "-0", "-r"])
        .arg(rt.join("rootfs"))
        .args(["-b", "/dev", "-b", "/proc", "-b", "/sys", "-b", "/sdcard"])
        .arg("-b")
        .arg(format!("{}:/dev/shm", rt.join("rootfs/dev/shm").display()))
        .args(["-w", "/root"])
        .args([
            "/usr/bin/env", "-i",
            "HOME=/root",
            "DISPLAY=:0",
            &format!("RES={}x{}x24", size.0, size.1),
            "WINEPREFIX=/root/.wine",
            "WINEARCH=win64",
            "PATH=/opt/wine/bin:/usr/local/bin:/usr/bin:/bin",
            "BOX64_DYNAREC_BIGBLOCK=1",
            "BOX64_DYNAREC_STRONGMEM=0",
            "BOX64_DYNAREC_FASTNAN=1",
            "BOX64_DYNAREC_FASTROUND=1",
            "LIBGL_ALWAYS_SOFTWARE=1",
            "/bin/sh", "-c", SCRIPT, "purowin"
        ]);

    if app.extension().is_some_and(|e| e.eq_ignore_ascii_case("msi")) {
        cmd.args(["msiexec", "/i"]);
    }
    cmd.arg(app)
        .stdout(Stdio::from(log.try_clone()?))
        .stderr(Stdio::from(log))
        .spawn()
}
