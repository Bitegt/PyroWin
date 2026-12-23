use std::{fs, io::{self, Cursor}, path::{Path, PathBuf}, process::{Child, Command, Stdio}};
pub const ARCHIVE: &str = "Вшито в APK";


// Вшиваем архив прямо в APK при сборке на GitHub
static EMBEDDED_ARCHIVE: &[u8] = include_bytes!("../assets/purowin-runtime.tar.gz");

// Встроенный дисплей: Xvfb рисует в файл, приложение его показывает.
const SCRIPT: &str = r#"rm -f /tmp/.X0-lock /tmp/.X11-unix/X0; mkdir -p /tmp/fb
Xvfb :0 -screen 0 $RES -fbdir /tmp/fb -nolisten tcp -ac & sleep 2
exec box64 /opt/wine/bin/wine64 "$@""#;

pub fn installed(data: &Path) -> bool {
    data.join("runtime/.ready").exists()
}

pub fn install(data: &Path) -> io::Result<()> {
    let dir = data.join("runtime");
    let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(Cursor::new(EMBEDDED_ARCHIVE)));
    
    // Важно для Android: не пытаться менять владельца файлов (chown), иначе будет ошибка
    tar.set_preserve_permissions(false);
    tar.set_unpack_xattrs(false);
    
    fs::create_dir_all(dir.join("tmp"))?;
    tar.unpack(&dir)?;

    // Выдаем права на запуск самому proot, loader и бинарникам внутри rootfs
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for bin in ["proot", "loader"] {
            let p = dir.join(bin);
            if p.exists() {
                let _ = fs::set_permissions(&p, fs::Permissions::from_mode(0o755));
            }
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
        .args(["-b", "/dev", "-b", "/proc", "-b", "/sys", "-b", "/sdcard", "-w", "/root"])
        .args(["/usr/bin/env", "-i", "HOME=/root", "DISPLAY=:0",
               &format!("RES={}x{}x24", size.0, size.1),
               "WINEPREFIX=/root/.wine", "PATH=/usr/local/bin:/usr/bin:/bin",
               "/bin/sh", "-c", SCRIPT, "purowin"]);
    if app.extension().is_some_and(|e| e.eq_ignore_ascii_case("msi")) {
        cmd.args(["msiexec", "/i"]);
    }
    cmd.arg(app)
        .stdout(Stdio::from(log.try_clone()?))
        .stderr(Stdio::from(log))
        .spawn()
}
