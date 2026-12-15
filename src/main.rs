#![forbid(unsafe_code)]
//! sigmaos-amf — CLI over the Amf entity store.
//!
//! Commands per entity (encoder (Encoder), stream (Stream)):
//!   <entity> add <id> [field ...] | list | get <id> | count
//!   stats
//!
//! Store: `--store PATH`, `$SIGMAOS_AMF_STORE`, else
//! `$XDG_STATE_HOME/sigmaos/amf.db`.

use amf::{Amf, Encoder, Stream};
use std::path::PathBuf;
use std::process::ExitCode;

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("sigmaos-amf: {msg}");
    ExitCode::FAILURE
}

const USAGE: &str = "usage: sigmaos-amf [--store PATH] <command>\n\
         \n\
         commands:\n         \x20 encoder add <id> [fields...] | list | get <id> | count\n\
         \x20 stream add <id> [fields...] | list | get <id> | count\n\
\
         \x20 stats";

fn usage() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2);
}

fn help() -> ! {
    println!("{USAGE}");
    std::process::exit(0);
}

fn store_path(args: &[String]) -> Result<(PathBuf, Vec<String>), ExitCode> {
    let mut path = std::env::var("SIGMAOS_AMF_STORE")
        .map(PathBuf::from)
        .ok()
        .or_else(|| {
            std::env::var("XDG_STATE_HOME")
                .ok()
                .map(|d| PathBuf::from(d).join("sigmaos/amf.db"))
        })
        .or_else(|| {
            std::env::var("HOME")
                .ok()
                .map(|h| PathBuf::from(h).join(".local/state/sigmaos/amf.db"))
        })
        .unwrap_or_else(|| PathBuf::from("amf.db"));
    let mut rest = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--store" {
            match it.next() {
                Some(p) => path = PathBuf::from(p),
                None => return Err(fail("--store requires a path")),
            }
        } else {
            rest.push(a.clone());
        }
    }
    Ok((path, rest))
}

fn arg_at(args: &[String], i: usize) -> &str {
    args.get(i).map(String::as_str).unwrap_or("")
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        help();
    }
    let (path, rest) = match store_path(&args) {
        Ok(v) => v,
        Err(code) => return code,
    };
    let mut mgr = match Amf::load_from(&path) {
        Ok(m) => m,
        Err(e) => return fail(format!("cannot load {}: {e}", path.display())),
    };
    let (cmd, rest) = match rest.split_first() {
        Some((c, sub)) => (c.as_str(), sub),
        None => usage(),
    };

    let mut dirty = false;
    match cmd {
        "encoder" => match rest.first().map(String::as_str) {
            Some("add") => {
                if rest.len() < 2 {
                    usage();
                }
                if let Err(err) = mgr.add_encoder(Encoder {
                    id: arg_at(rest, 1).to_string(),
                    name: arg_at(rest, 2).to_string(),
                    codec: arg_at(rest, 3).to_string(),
                }) {
                    return fail(err);
                }
                dirty = true;
            }
            Some("list") => {
                for item in mgr.encoder_items() {
                    println!(
                        "{}",
                        [item.id.as_str(), item.name.as_str(), item.codec.as_str()].join("\t")
                    );
                }
            }
            Some("get") => {
                let id = match rest.get(1) {
                    Some(i) => i,
                    None => usage(),
                };
                match mgr.get_encoder(id) {
                    Some(item) => println!(
                        "{}",
                        [item.id.as_str(), item.name.as_str(), item.codec.as_str()].join("\t")
                    ),
                    None => return fail(format!("no encoder {id:?}")),
                }
            }
            Some("count") => println!("{}", mgr.encoder_items().count()),
            _ => usage(),
        },
        "stream" => match rest.first().map(String::as_str) {
            Some("add") => {
                if rest.len() < 2 {
                    usage();
                }
                mgr.add_stream(Stream {
                    id: arg_at(rest, 1).to_string(),
                    encoder_id: arg_at(rest, 2).to_string(),
                    bitrate: arg_at(rest, 3).to_string(),
                });
                dirty = true;
            }
            Some("list") => {
                for item in mgr.stream_items() {
                    println!(
                        "{}",
                        [
                            item.id.as_str(),
                            item.encoder_id.as_str(),
                            item.bitrate.as_str()
                        ]
                        .join("\t")
                    );
                }
            }
            Some("get") => {
                let id = match rest.get(1) {
                    Some(i) => i,
                    None => usage(),
                };
                match mgr.get_stream(id) {
                    Some(item) => println!(
                        "{}",
                        [
                            item.id.as_str(),
                            item.encoder_id.as_str(),
                            item.bitrate.as_str()
                        ]
                        .join("\t")
                    ),
                    None => return fail(format!("no stream {id:?}")),
                }
            }
            Some("count") => println!("{}", mgr.stream_items().count()),
            _ => usage(),
        },
        "stats" => {
            println!("encoder: {}", mgr.encoder_items().count());
            println!("stream: {}", mgr.stream_items().count());
        }
        _ => usage(),
    }

    if dirty {
        if let Err(e) = mgr.save_to(&path) {
            return fail(format!("cannot save {}: {e}", path.display()));
        }
    }
    ExitCode::SUCCESS
}
