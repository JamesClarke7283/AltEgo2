//! Gadgets that need more than one JSON request.

mod cert;
mod cymru;
mod dns;
mod espy;
mod files;
mod hackertarget;
mod lookup;
mod net;
mod search;
mod stix;
pub(crate) mod text;
mod transform;
mod wappalyzer;
mod web;
mod whois;

use crate::engine::Ctx;
use crate::model::Found;

pub(crate) type Res = Result<Vec<Found>, String>;

pub(crate) async fn run(ctx: &Ctx<'_>, call: &str) -> Res {
    let (name, arg) = call.split_once(':').unwrap_or((call, ""));
    match name {
        "dns" => dns::records(ctx, arg).await,
        "resolve" => dns::resolve(ctx).await,
        "ptr" => dns::reverse(ctx).await,
        "axfr" => dns::zone_transfer(ctx).await,
        "brute" => dns::brute(ctx, arg).await,
        "enumerate" => dns::enumerate(ctx).await,
        "dyndns" => dns::dyndns(ctx).await,
        "ports" => dns::web_ports(ctx).await,
        "quick_site" => dns::quick_site(ctx).await,
        "twist" => dns::twist(ctx).await,

        "whois" => whois::whois(ctx, arg).await,

        "net" => net::run(ctx, arg),
        "text" => text::run(ctx, arg),
        "props" => text::properties(ctx, arg),

        "wappalyzer" => wappalyzer::technologies(ctx).await,
        "web" => web::page(ctx, arg).await,
        "mirror" => web::mirror(ctx, arg).await,
        "profile" => web::profile(ctx).await,
        "telegram" => web::telegram(ctx).await,
        "metadata" => files::metadata(ctx).await,
        "exif" => files::exif(ctx).await,
        "stix" => stix::objects(ctx, arg).await,

        "geospy" => files::geospy(ctx).await,
        "cymru" => cymru::run(ctx, arg).await,
        "espy" => espy::run(ctx, arg).await,
        "hackertarget" => hackertarget::run(ctx, arg).await,

        "transform" => transform::run(ctx).await,

        "cert" => cert::live(ctx, arg).await,
        "search" => search::run(ctx, arg).await,

        "wayback" => lookup::wayback(ctx, arg).await,
        "pgp" => lookup::pgp(ctx, arg).await,
        "pwned_password" => lookup::pwned_password(ctx).await,
        "watson" => lookup::watson(ctx, arg).await,
        _ => {
            debug_assert!(false, "unknown native gadget {call}");
            Err("This gadget is not available.".into())
        }
    }
}

/// Every name [`run`] understands, so a test can check the catalogue.
#[cfg(test)]
pub(crate) const NAMES: &[&str] = &[
    "dns", "resolve", "ptr", "axfr", "brute", "enumerate", "dyndns", "ports", "quick_site", "twist", "whois", "net",
    "text", "props", "wappalyzer", "web", "mirror", "profile", "telegram", "metadata", "exif", "stix", "geospy", "cymru", "espy", "hackertarget", "transform", "cert", "search", "wayback", "pgp",
    "pwned_password", "watson",
];
