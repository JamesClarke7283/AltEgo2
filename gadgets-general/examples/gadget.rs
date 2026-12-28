//! Try gadgets from the command line.
//!
//!     gadget list                        every gadget
//!     gadget urls                        the request each REST gadget would send, with dummy keys
//!     gadget run ID ENTITY VALUE [P=V]…  run one; keys come from KEY_<PROVIDER>_<FIELD>
use std::collections::BTreeMap;

use gadgets_general::*;

fn env_keys() -> Settings {
    let mut s = Settings::default();
    for p in providers() {
        for k in p.keys {
            if let Ok(v) = std::env::var(format!("KEY_{}_{}", p.id, k.id).to_uppercase()) {
                s.keys.insert(format!("{}.{}", p.id, k.id), v);
            }
        }
    }
    s
}

fn sample(entity: &str) -> RunRequest {
    let value = match entity {
        "Domain" | "DNSName" | "Website" => "example.com",
        "IPv4Address" => "8.8.8.8",
        "IPv6Address" => "2001:4860:4860::8888",
        "Netblock" => "8.8.8.0/24",
        "AS" => "15169",
        "EmailAddress" => "test@example.com",
        "URL" => "https://example.com/",
        "Hash" => "275a021bbfb6489e54d471899f7db9d1663fc695ec2fe2a2c4538aabf651fd0f",
        "CVE" => "CVE-2021-44228",
        "PhoneNumber" => "+14155552671",
        _ => "test",
    };
    // Every property any request asks for.
    let requests = providers().iter().flat_map(|p| p.gadgets).filter_map(|g| match g.run {
        Run::Rest { request, .. } => Some(request),
        Run::Native(_) => None,
    });
    let names = requests.flat_map(|r| r.split("<prop:").skip(1)).filter_map(|r| r.split(['>', '|']).next());
    let properties = names.map(|n| (n.to_string(), "1".to_string())).collect();
    RunRequest { gadget: String::new(), entity: entity.into(), value: value.into(), properties }
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["list"] => {
            for p in providers() {
                for g in p.gadgets {
                    println!("{}\t{}\t{}", g.id(p), g.label, g.inputs);
                }
            }
        }
        ["urls"] => {
            let mut s = Settings::default();
            for p in providers() {
                for k in p.keys.iter().filter(|k| k.required) {
                    s.keys.insert(format!("{}.{}", p.id, k.id), "dummy".into());
                }
            }
            for (id, method, url, body) in request_urls(&s, sample) {
                println!("{id}\t{method}\t{url}\t{body}");
            }
        }
        ["run", id, entity, value, ref props @ ..] => {
            let properties: BTreeMap<_, _> =
                props.iter().filter_map(|p| p.split_once('=')).map(|(k, v)| (k.to_string(), v.to_string())).collect();
            let req = RunRequest { gadget: id.into(), entity: entity.into(), value: value.into(), properties };
            match run(&req, &env_keys()).await {
                Ok(out) => {
                    println!("OK {}{}", out.results.len(), if out.truncated { "+" } else { "" });
                    for r in out.results {
                        println!("  {} {:?} {:?}", r.entity, r.value, r.properties);
                    }
                }
                Err(e) => println!("ERR {e}"),
            }
        }
        _ => eprintln!("usage: gadget list | urls | run ID ENTITY VALUE [PROPERTY=VALUE]..."),
    }
}
