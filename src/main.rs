use std::{
    io::Write,
    path::{Path, PathBuf},
};

use clap::Parser;

#[derive(Parser)]
struct Args {
    #[arg(short, long, default_value_t = false, required = false)]
    user: bool,

    #[arg(short, long, default_value_t = true, required = false)]
    restart: bool,

    #[arg(short, long, default_value_t = false, required = false)]
    enable: bool,

    #[arg(short, long, required = false)]
    service_name: Option<String>,

    #[arg(short, long, required = false)]
    description: Option<String>,

    path_to_executable: String,
}

fn main() {
    let args = Args::parse();
    let path = std::path::absolute(Path::new(&args.path_to_executable)).unwrap();
    let mut service_name = args
        .service_name
        .clone()
        .unwrap_or(path.to_str().unwrap().to_owned().replace("/", "_"));
    service_name.push_str(".service");

    let service = format!(
        r"
[Unit]
Description={}
After=network.target

[Service]
ExecStart={}
Restart=unless-stopped

[Install]
WantedBy=multi-user.target",
        args.description.as_ref().map_or(
            args.service_name
                .as_ref()
                .map_or(args.path_to_executable.as_str(), |s| s.as_str()),
            |s| s.as_str()
        ),
        path.to_str().unwrap(),
    );
    let mut service_dir_path = if !args.user {
        PathBuf::from("/etc/systemd/system/")
    } else {
        let mut ret = std::env::home_dir().unwrap();
        ret.push(".config/systemd/user");
        ret
    };
    std::fs::create_dir_all(&service_dir_path).unwrap();
    service_dir_path.push(&service_name);
    let mut service_file = std::fs::File::create(&service_dir_path).unwrap();
    service_file.write_all(service.as_bytes()).unwrap();
    eprintln!("Written a file to: {:?}", service_dir_path);

    let daemon_reload_out = if args.user {
        std::process::Command::new("systemctl")
            .args(["--user", "daemon-reload"])
            .output()
            .unwrap()
    } else {
        std::process::Command::new("systemctl")
            .args(["daemon-reload"])
            .output()
            .unwrap()
    };
    assert!(daemon_reload_out.status.success());
    eprintln!("Reloaded services");

    if args.restart {
        let restart_out = if args.user {
            std::process::Command::new("systemctl")
                .args(["--user", "restart", &service_name])
                .output()
                .unwrap()
        } else {
            std::process::Command::new("systemctl")
                .args(["restart", &service_name])
                .output()
                .unwrap()
        };
        assert!(restart_out.status.success());
        eprintln!("Service {service_name} restarted");
    }

    if args.enable {
        let restart_out = if args.user {
            std::process::Command::new("systemctl")
                .args(["--user", "enable", &service_name])
                .output()
                .unwrap()
        } else {
            std::process::Command::new("systemctl")
                .args(["enable", &service_name])
                .output()
                .unwrap()
        };
        assert!(restart_out.status.success());
        eprintln!("Service {service_name} enabled");
    }
}
