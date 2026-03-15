use std::{env::current_dir, io::Write, path::PathBuf};

use clap::Parser;

#[derive(Parser)]
struct Args {
    /// A user service, not system-wide
    #[arg(short, long, default_value_t = false, required = false)]
    user: bool,

    /// Restart the service
    #[arg(short, long, default_value_t = true, required = false)]
    restart: bool,

    /// Enable the service
    #[arg(short, long, default_value_t = false, required = false)]
    enable: bool,

    /// The name of the service
    #[arg(short, long, required = false)]
    service_name: Option<String>,

    /// The description of the service
    #[arg(short, long, required = false)]
    description: Option<String>,

    /// Set the working directory of the service, CWD by default
    #[arg(short, long, required = false)]
    work_dir: Option<PathBuf>,

    /// A path to the executable
    path_to_executable: PathBuf,

    /// Additional arguments
    #[arg(short, long, required = false)]
    args: Option<String>,
}

fn main() {
    let args = Args::parse();
    let exe_path = std::path::absolute(&args.path_to_executable)
        .expect("The path to the executable can be made absolute");

    if !exe_path.is_file() {
        eprintln!("{exe_path:?} is not a file");
    }

    let work_dir = args.work_dir.unwrap_or({
        let Ok(ret) = current_dir() else {
            eprintln!("Failed to get the current directory");
            return;
        };
        ret
    });

    let mut service_name = args
        .service_name
        .clone()
        .unwrap_or(exe_path.to_str().unwrap().to_owned().replace("/", "_"));

    service_name.push_str(".service");

    let service = format!(
        r"
[Unit]
Description={}
After=network.target

[Service]
ExecStart={} {}
WorkingDirectory={}

[Install]
WantedBy=multi-user.target",
        args.description.as_ref().map_or(
            args.service_name
                .as_ref()
                .map_or(args.path_to_executable.to_str().unwrap(), |s| s.as_str()),
            |s| s.as_str()
        ),
        exe_path
            .to_str()
            .expect("the path to the executable should be utf8"),
        args.args.unwrap_or(String::new()),
        work_dir.to_str().expect("the work dir should be utf8"),
    );
    let mut service_dir_path = if !args.user {
        PathBuf::from("/etc/systemd/system/")
    } else {
        let Some(mut ret) = std::env::home_dir() else {
            eprintln!("Unable to get the home directory");
            return;
        };
        ret.push(".config/systemd/user");
        ret
    };
    std::fs::create_dir_all(&service_dir_path)
        .expect("Should be able to create a directory for the service");
    service_dir_path.push(&service_name);

    let mut service_file =
        std::fs::File::create(&service_dir_path).expect("Sould be able to create a service file");
    service_file
        .write_all(service.as_bytes())
        .expect("Should be able to write to the service file");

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
    if !daemon_reload_out.status.success() {
        eprintln!(
            "Failed to reload the services: {}, {}",
            String::from_utf8_lossy(&daemon_reload_out.stdout),
            String::from_utf8_lossy(&daemon_reload_out.stderr)
        );
        return;
    }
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
        if !restart_out.status.success() {
            eprintln!("Failed to restart {service_name}");
            return;
        }
        eprintln!("Service {service_name} restarted");
    }

    if args.enable {
        let enable_out = if args.user {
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
        if !enable_out.status.success() {
            eprintln!("Failed to enable {service_name}");
            return;
        }
        eprintln!("Service {service_name} enabled");
    }
}
