//! OpenDeck strongSwan plugin — native Rust.
//!
//! Launched by OpenDeck, it speaks the OpenAction WebSocket protocol through the
//! `openaction` crate and drives charon over its VICI socket through `rsvici`.
//! `opendeck-strongswan --status` prints what the plugin sees of charon and exits.

mod actions;
mod exclusive;
mod render;
mod vici;
mod vpn;

use actions::connection::{self, ConnectionAction, Keys};
use openaction::global_events::*;
use openaction::*;

use crate::vpn::Vpn;

struct Global {
	vpn: Vpn,
}

#[async_trait]
impl GlobalEventHandler for Global {
	async fn plugin_ready(&self) -> OpenActionResult<()> {
		get_global_settings().await
	}

	async fn did_receive_global_settings(
		&self,
		event: DidReceiveGlobalSettingsEvent,
	) -> OpenActionResult<()> {
		match serde_json::from_value(event.payload.settings) {
			Ok(settings) => exclusive::store(settings),
			Err(error) => log::warn!("unreadable global settings, ignored: {error}"),
		}
		log::info!("exclusive pairs: {:?}", exclusive::get().exclusive);
		Ok(())
	}

	async fn system_did_wake_up(&self, _event: SystemDidWakeUpEvent) -> OpenActionResult<()> {
		self.vpn.kick();
		Ok(())
	}
}

const USAGE: &str = "\
opendeck-strongswan: strongSwan VPN plugin for OpenDeck, which launches it.

Usage:
  opendeck-strongswan --status   print the connections and their state as the plugin sees them
  opendeck-strongswan --help     print this help
";

#[tokio::main]
async fn main() -> OpenActionResult<()> {
	let args: Vec<String> = std::env::args().collect();
	match args.get(1).map(String::as_str) {
		Some("--status") => {
			status().await;
			return Ok(());
		}
		Some("-h" | "--help") => {
			print!("{USAGE}");
			return Ok(());
		}
		_ if !args.iter().any(|arg| arg == "-port") => {
			eprint!("{USAGE}");
			std::process::exit(2);
		}
		_ => {}
	}

	// Logs go to stdout, which OpenDeck redirects into the plugin log file
	// (~/.local/share/opendeck/logs/plugins/<uuid>.log). UTC, to the millisecond.
	{
		use simplelog::*;
		let config = ConfigBuilder::new()
			.set_time_format_custom(format_description!(
				"[year]-[month]-[day] [hour]:[minute]:[second].[subsecond digits:3]"
			))
			.build();
		if let Err(error) = TermLogger::init(
			LevelFilter::Info,
			config,
			TerminalMode::Stdout,
			ColorChoice::Never,
		) {
			eprintln!("Logger initialization failed: {error}");
		}
	}

	let vpn = Vpn::default();
	let keys = Keys::default();

	set_global_event_handler(Box::leak(Box::new(Global { vpn: vpn.clone() })));
	register_action(ConnectionAction {
		vpn: vpn.clone(),
		keys: keys.clone(),
	})
	.await;

	tokio::spawn(vpn::monitor(vpn.clone()));
	{
		let vpn = vpn.clone();
		tokio::spawn(async move {
			let mut changes = vpn.subscribe();
			while changes.changed().await.is_ok() {
				connection::refresh_all(&vpn, &keys).await;
			}
		});
	}

	run(args).await
}

/// Print the connections and SAs charon reports, the way the keys read them.
async fn status() {
	let mut client = match vici::connect().await {
		Ok(client) => client,
		Err(error) => {
			eprintln!("{}: {error}", vici::location());
			std::process::exit(1);
		}
	};
	let conns = vici::list_conns(&mut client).await;
	let sas = vici::list_sas(&mut client).await;
	match (conns, sas) {
		(Ok(conns), Ok(sas)) => {
			for conn in conns {
				let status = sas.get(&conn.name).copied().unwrap_or_default();
				println!(
					"{:<16} {status:?}  children: {}",
					conn.name,
					conn.children.join(", ")
				);
			}
		}
		(Err(error), _) | (_, Err(error)) => {
			eprintln!("{error}");
			std::process::exit(1);
		}
	}
}
