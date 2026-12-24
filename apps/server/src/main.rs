//! The program of the mini PC.

use std::{
    error::Error,
    io::{BufRead, IsTerminal},
    net::{Ipv4Addr, SocketAddr},
    path::{Path, PathBuf},
    process::ExitCode,
};

use clap::{Parser, Subcommand};
use protocol::Secret;
use server::{Announcement, Clocks, Config, Server, link_admin, local_address, terminal_qr};
use tracing::Level;

#[derive(Parser)]
#[command(name = "lola-server", version, about = "The server of Lola")]
struct Cli {
    /// Directory of the database and the keys
    #[arg(long, global = true, default_value = "/var/lib/lola")]
    dades: PathBuf,
    /// Port of the server
    #[arg(long, global = true, default_value_t = 7420)]
    port: u16,
    /// Host and port the devices connect to, if it cannot be guessed
    #[arg(long, global = true)]
    adreca: Option<String>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Serve the devices of the house
    Serveix {
        /// A folder of a USB drive where every backup is also copied
        #[arg(long)]
        usb: Option<PathBuf>,
        /// Where the `lola-<version>.apk` files to offer to the devices are
        #[arg(long, default_value = "/usr/share/lola/apk")]
        apk: PathBuf,
    },
    /// Put a backup back, with the server stopped
    Restaura {
        /// A file of the folder `backups` of the data
        fitxer: PathBuf,
    },
    /// Print a QR that links one administration device
    VinculaAdmin {
        /// Name of the wifi to put in the QR; its password is read from the
        /// standard input
        #[arg(long)]
        wifi: Option<String>,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    // INFO whatever the environment asks for: more detail could have secrets.
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .init();
    let listen = SocketAddr::from((Ipv4Addr::UNSPECIFIED, cli.port));
    let done = match cli.command {
        Command::Serveix { usb, apk } => serve(cli.dades, listen, cli.adreca, usb, apk),
        Command::Restaura { fitxer } => restore_backup(&cli.dades, &fitxer),
        Command::VinculaAdmin { wifi } => {
            let address = cli.adreca.unwrap_or_else(|| local_address(listen));
            print_pairing(&cli.dades, &address, wifi.as_deref())
        }
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn serve(
    data: PathBuf,
    listen: SocketAddr,
    address: Option<String>,
    backup_usb: Option<PathBuf>,
    apk_dir: PathBuf,
) -> Result<(), Box<dyn Error>> {
    let server = Server::bind(Config {
        data,
        listen,
        address,
        clocks: Clocks::default(),
        backup_usb,
        apk_dir: Some(apk_dir),
    })?;
    // Without it everything works but finding the server at a new address.
    let _announcement = Announcement::start(server.addr().port(), server.fingerprint())
        .inspect_err(|error| tracing::warn!("cannot announce the server: {error}"));
    let runtime = tokio::runtime::Runtime::new()?;
    runtime.block_on(async {
        let shutdown = shutdown()?;
        server.run(shutdown).await
    })?;
    Ok(())
}

fn restore_backup(data: &Path, file: &Path) -> Result<(), Box<dyn Error>> {
    server::restore(&data.join("lola.db"), file)?;
    println!("Restored. Start the server again.");
    Ok(())
}

/// Ends when the system or the keyboard asks the program to stop.
fn shutdown() -> std::io::Result<impl Future<Output = ()>> {
    use tokio::signal::unix::{SignalKind, signal};

    let mut terminate = signal(SignalKind::terminate())?;
    let mut interrupt = signal(SignalKind::interrupt())?;
    Ok(async move {
        tokio::select! {
            _ = terminate.recv() => {}
            _ = interrupt.recv() => {}
        }
    })
}

fn print_pairing(data: &Path, address: &str, wifi: Option<&str>) -> Result<(), Box<dyn Error>> {
    let password = wifi.map(|_| read_password()).transpose()?;
    let (pairing, _) = link_admin(
        data,
        address,
        wifi.zip(password.as_ref()),
        &Clocks::default(),
    )?;
    println!("{}", terminal_qr(&pairing.to_qr())?);
    println!("Scan it with the app, or type:");
    println!();
    println!("Address: {}", pairing.server);
    println!("Code: {}", pairing.code.expose());
    println!("Fingerprint: {}", pairing.fingerprint);
    println!();
    println!("Good for one device, for 10 minutes.");
    Ok(())
}

fn read_password() -> std::io::Result<Secret> {
    let mut stdin = std::io::stdin().lock();
    if stdin.is_terminal() {
        eprintln!("Password of the wifi:");
    }
    let mut line = String::new();
    stdin.read_line(&mut line)?;
    Ok(Secret::new(line.trim_end_matches(['\r', '\n'])))
}
