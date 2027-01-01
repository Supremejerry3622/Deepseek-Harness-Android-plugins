mod config;
mod mcp;
mod net_discover;
mod otg_bridge;
mod remote_adb;
mod ssh_pc;

use crate::config::{ensure_wrappers_installed, HubConfig, VERSION};
use crate::mcp::{collect_status, handle_tool_call, run_hub_setup, run_mcp_server};
use crate::net_discover::discover_all;
use crate::otg_bridge::{list_otg_devices, otg_connect_adb, otg_disconnect};
use crate::remote_adb::list_adb_devices;
use crate::ssh_pc::generate_bootstrap;
use serde_json::json;
use std::env;
use std::process;

fn print_help() {
    println!(
        "AGY Device Hub v{VERSION} — Centro portatil de diagnostico multi-dispositivo (PC + Android + USB OTG)\n\n\
        Uso:\n\
          agy-hub status [--json]                       Estado de SSH, ADB, llave Ed25519, USB Tethering y puente USB OTG\n\
          agy-hub setup                                 Instala openssh + android-tools, genera llave Ed25519 y repara wrappers\n\
          agy-hub discover [--ms N]                     Escanea USB Tethering, LAN/Hotspot mDNS, Tailscale y USB OTG\n\
          agy-hub bootstrap <windows|macos|ubuntu|android>\n\
          agy-hub profiles                              Lista perfiles de dispositivos guardados\n\
          agy-hub pc diag <perfil|user@host>            Diagnostico completo (Windows/macOS/Linux)\n\
          agy-hub pc exec <perfil|user@host> \"<cmd>\"    Ejecuta comando en PC remoto\n\
          agy-hub otg list                              Lista dispositivos USB OTG (ADB / Serial) del puente APK\n\
          agy-hub otg connect [device_id] [--tcpip]     Conecta un Android por cable USB OTG\n\
          agy-hub otg disconnect [device_id] [port]     Cierra el tunel USB OTG\n\
          agy-hub android list                          Lista dispositivos ADB (separando local vs remotos/OTG)\n\
          agy-hub android pair <ip:puerto> <6-digitos> [puerto_conn]\n\
          agy-hub android connect [ip:puerto]           Conecta Android remoto por Depuracion Inalambrica\n\
          agy-hub android diag [serial]                 Diagnostico completo de Android remoto/OTG\n"
    );
}

fn print_json(v: &impl serde::Serialize) {
    println!(
        "{}",
        serde_json::to_string_pretty(v).unwrap_or_else(|_| "{}".to_string())
    );
}

fn run_cli(args: &[String]) -> i32 {
    let _ = ensure_wrappers_installed();
    if args.is_empty() || matches!(args[0].as_str(), "help" | "-h" | "--help") {
        print_help();
        return 0;
    }

    let cfg = HubConfig::load();
    match args[0].as_str() {
        "status" => {
            let st = collect_status();
            if args.iter().any(|a| a == "--json") {
                print_json(&st);
                return 0;
            }
            println!("AGY Device Hub v{}", st.version);
            println!(
                "  OpenSSH / SCP        : {} / {} ({})",
                st.ssh_installed,
                st.scp_installed,
                st.ssh_path.as_deref().unwrap_or("-")
            );
            println!(
                "  ADB                  : {} ({})",
                st.adb_installed,
                st.adb_path.as_deref().unwrap_or("-")
            );
            println!(
                "  Llave Ed25519        : {} ({})",
                st.ssh_key_present, st.ssh_key_path
            );
            println!(
                "  USB Tethering activo : {} | Interfaces: {}",
                st.usb_tethering_active,
                st.local_interfaces
                    .iter()
                    .map(|i| format!("{}={} [{}]", i.name, i.ipv4, i.kind))
                    .collect::<Vec<_>>()
                    .join(", ")
            );
            println!(
                "  Puente APK USB OTG   : {} ({}) [{}]",
                if st.otg_bridge.bridge_online { "ONLINE" } else { "OFFLINE" },
                st.otg_bridge.bridge_url,
                st.otg_bridge.bridge_source
            );
            println!(
                "  Perfiles guardados   : {} | Dispositivos ADB: {}",
                st.profiles_count,
                st.adb_devices.len()
            );
            0
        }
        "setup" => match run_hub_setup() {
            Ok(v) => {
                print_json(&v);
                0
            }
            Err(e) => {
                eprintln!("Error: {e}");
                1
            }
        },
        "discover" => {
            let ms = args
                .windows(2)
                .find(|w| w[0] == "--ms")
                .and_then(|w| w[1].parse::<u64>().ok())
                .unwrap_or(1_200)
                .clamp(200, 5_000);
            print_json(&discover_all(&cfg, ms));
            0
        }
        "bootstrap" => {
            let os = args.get(1).map(|s| s.as_str()).unwrap_or("windows");
            print_json(&generate_bootstrap(os));
            0
        }
        "profiles" => {
            print_json(&cfg.profiles);
            0
        }
        "pc" => {
            let sub = args.get(1).map(|s| s.as_str()).unwrap_or("");
            match sub {
                "diag" | "diagnose" => {
                    let Some(target) = args.get(2) else {
                        eprintln!("Uso: agy-hub pc diag <perfil|user@host>");
                        return 2;
                    };
                    match handle_tool_call("pc_diagnose", &json!({ "target": target })) {
                        Ok(v) => {
                            print_json(&v);
                            0
                        }
                        Err(e) => {
                            eprintln!("Error: {e}");
                            1
                        }
                    }
                }
                "exec" => {
                    if args.len() < 4 {
                        eprintln!("Uso: agy-hub pc exec <perfil|user@host> \"<comando>\"");
                        return 2;
                    }
                    let target = &args[2];
                    let cmd_str = args[3..].join(" ");
                    match handle_tool_call(
                        "pc_exec",
                        &json!({ "target": target, "command": cmd_str }),
                    ) {
                        Ok(v) => {
                            print_json(&v);
                            0
                        }
                        Err(e) => {
                            eprintln!("Error: {e}");
                            1
                        }
                    }
                }
                _ => {
                    eprintln!("Uso: agy-hub pc <diag|exec> ...");
                    2
                }
            }
        }
        "otg" => {
            let sub = args.get(1).map(|s| s.as_str()).unwrap_or("list");
            match sub {
                "list" => {
                    print_json(&list_otg_devices(&cfg));
                    0
                }
                "connect" => {
                    let promote = args.iter().any(|a| a == "--tcpip");
                    let dev_id = args
                        .get(2)
                        .and_then(|s| s.parse::<i64>().ok());
                    match otg_connect_adb(&cfg, dev_id, true, promote) {
                        Ok(v) => {
                            print_json(&v);
                            if v.ok { 0 } else { 1 }
                        }
                        Err(e) => {
                            eprintln!("Error: {e}");
                            1
                        }
                    }
                }
                "disconnect" => {
                    let dev_id = args.get(2).and_then(|s| s.parse::<i64>().ok());
                    let port = args.get(3).and_then(|s| s.parse::<u16>().ok());
                    match otg_disconnect(&cfg, dev_id, port) {
                        Ok(v) => {
                            print_json(&v);
                            0
                        }
                        Err(e) => {
                            eprintln!("Error: {e}");
                            1
                        }
                    }
                }
                _ => {
                    eprintln!("Uso: agy-hub otg <list|connect|disconnect>");
                    2
                }
            }
        }
        "android" => {
            let sub = args.get(1).map(|s| s.as_str()).unwrap_or("list");
            match sub {
                "list" => {
                    print_json(&list_adb_devices(&cfg));
                    0
                }
                "pair" => {
                    if args.len() < 4 {
                        eprintln!("Uso: agy-hub android pair <ip:puerto> <6-digitos> [puerto_conn]");
                        return 2;
                    }
                    match handle_tool_call(
                        "remote_android_connect",
                        &json!({
                            "mode": "wireless_pair",
                            "endpoint": args[2],
                            "pairing_code": args[3],
                            "connect_endpoint": args.get(4)
                        }),
                    ) {
                        Ok(v) => {
                            print_json(&v);
                            0
                        }
                        Err(e) => {
                            eprintln!("Error: {e}");
                            1
                        }
                    }
                }
                "connect" => match handle_tool_call(
                    "remote_android_connect",
                    &json!({
                        "mode": "wireless_connect",
                        "endpoint": args.get(2)
                    }),
                ) {
                    Ok(v) => {
                        print_json(&v);
                        0
                    }
                    Err(e) => {
                        eprintln!("Error: {e}");
                        1
                    }
                },
                "diag" | "diagnose" => match handle_tool_call(
                    "remote_android_diagnose",
                    &json!({ "serial": args.get(2) }),
                ) {
                    Ok(v) => {
                        print_json(&v);
                        0
                    }
                    Err(e) => {
                        eprintln!("Error: {e}");
                        1
                    }
                },
                _ => {
                    eprintln!("Uso: agy-hub android <list|pair|connect|diag>");
                    2
                }
            }
        }
        other => {
            eprintln!("Subcomando desconocido: {other}");
            print_help();
            2
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() >= 2 && args[1] == "cli" {
        process::exit(run_cli(&args[2..]));
    }
    if args.len() >= 2 && args[1] != "mcp" {
        process::exit(run_cli(&args[1..]));
    }
    process::exit(run_mcp_server());
}
