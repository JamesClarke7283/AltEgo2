//! The gadget catalogue. One file per theme, one [`Provider`] per source.

mod blockchain;
mod builtin;
mod business;
mod crowlingo;
mod network;
mod people;
mod premium;
mod social;
mod threat;
mod vulns;

use std::sync::LazyLock;

use crate::model::{Gadget, Provider};

static ALL: LazyLock<Vec<&'static Provider>> = LazyLock::new(|| {
    [
        builtin::PROVIDERS,
        social::PROVIDERS,
        people::PROVIDERS,
        network::PROVIDERS,
        threat::PROVIDERS,
        vulns::PROVIDERS,
        premium::PROVIDERS,
        business::PROVIDERS,
        blockchain::PROVIDERS,
    ]
    .concat()
    .into_iter()
    .collect()
});

/// Every provider, in menu order.
pub fn providers() -> &'static [&'static Provider] {
    &ALL
}

pub fn find(id: &str) -> Option<(&'static Provider, &'static Gadget)> {
    let provider_id = id.split('/').next()?;
    let p = providers().iter().find(|p| p.id == provider_id)?;
    p.gadgets.iter().find(|g| g.id(p) == id).map(|g| (*p, g))
}

/// The gadgets for an entity type, grouped by provider.
pub fn gadgets_for(entity: &str) -> Vec<(&'static Provider, Vec<&'static Gadget>)> {
    providers()
        .iter()
        .map(|p| (*p, p.gadgets.iter().filter(|g| g.inputs.split(' ').any(|i| i == "*" || is_a(entity, i))).collect::<Vec<_>>()))
        .filter(|(_, g)| !g.is_empty())
        .collect()
}

/// Is `entity` the type `kind`, or a more specific form of it?
pub fn is_a(entity: &str, kind: &str) -> bool {
    let mut cur = Some(entity);
    while let Some(e) = cur {
        if e == kind {
            return true;
        }
        cur = parent(e);
    }
    false
}

/// The more general type an entity can stand in for.
fn parent(entity: &str) -> Option<&'static str> {
    Some(match entity {
        "Website" | "MXRecord" | "NSRecord" | "ARecord" | "AAAARecord" => "DNSName",
        "CVE" | "Banner" | "Tag" | "Malware" | "MalwareFamily" | "Software" => "Phrase",
        "CIDR" => "Netblock",
        "JARMFingerprint" => return None,
        "Company" | "EducationInstitution" | "Gang" | "PoliticalMovement" | "ReligiousGroup" => "Organization",
        "ISP" => "Company",
        "PhoneNumberMobile" | "PhoneNumberOffice" | "PhoneNumberResidential" => "PhoneNumber",
        "Businessman" | "Child" | "BadGuy" | "Female" | "GoodGuy" | "GovernmentOfficial" | "Lawyer" | "Male" | "CryptocurrencyOwner" => "Person",
        "BusinessLeader" => "Businessman",
        "DrugDealer" | "GangMember" | "SexOffender" | "Terrorist" | "Unsub" => "BadGuy",
        "GangLeader" => "GangMember",
        "TerroristLeader" => "Terrorist",
        "Judge" | "LawOfficer" | "MilitaryOfficer" => "GoodGuy",
        "Airport" | "Harbor" | "TrainStation" => "TransportHub",
        "Church" | "City" | "Country" | "CrimeScene" | "Home" | "Office" | "Prison" | "Region" | "Shop" | "TransportHub" => "Location",
        "BTCAddress" | "BCHAddress" | "DogecoinAddress" | "ETHAddress" | "LTCAddress" => "CryptocurrencyAddress",
        "BTCTransaction" | "BCHTransaction" | "DogecoinTransaction" | "ETHTransaction" | "LTCTransaction" => "CryptocurrencyTransaction",
        "Name" => "Person",
        _ if entity.len() > "Affiliation".len() && entity.starts_with("Affiliation") => "Affiliation",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::model::Run;

    #[test]
    fn ids_are_unique_and_resolve() {
        let mut seen = HashSet::new();
        for p in providers() {
            assert!(!p.gadgets.is_empty() && !p.about.is_empty() && p.site.starts_with("https://"), "{}", p.id);
            for g in p.gadgets {
                let id = g.id(p);
                assert!(seen.insert(id.clone()), "duplicate gadget {id}");
                assert_eq!(find(&id).map(|(_, f)| f.label), Some(g.label));
            }
        }
    }

    #[test]
    fn subtypes_inherit_gadgets() {
        assert!(is_a("TerroristLeader", "Person"));
        assert!(is_a("AffiliationFacebook", "Affiliation"));
        assert!(is_a("ISP", "Organization"));
        assert!(!is_a("Affiliation", "Person"));
        assert!(!is_a("Person", "Judge"));
    }

    /// Placeholders, credentials and output rules all have to make sense.
    #[test]
    #[cfg(feature = "native")]
    fn every_row_is_well_formed() {
        for p in providers() {
            let known = |k: &str| p.keys.iter().any(|f| f.id == k);
            assert!(p.sign.is_none() || known("id") && known("secret"), "{}", p.id);
            let templates = p.headers.iter().map(|h| h.1).chain([p.base, p.query]).chain(p.basic.into_iter().flat_map(|b| [b.0, b.1]));
            let templates = templates.chain(p.oauth.into_iter().flat_map(|o| [o.token_url, o.form]));
            let requests = p.gadgets.iter().filter_map(|g| if let Run::Rest { request, .. } = g.run { Some(request) } else { None });
            for t in templates.chain(requests) {
                for ph in t.split('<').skip(1).filter_map(|s| s.split_once('>')).map(|s| s.0) {
                    let mut parts = ph.split('|');
                    let name = parts.next().unwrap();
                    // " << " introduces a request body.
                    if name.trim().is_empty() || name.starts_with(' ') {
                        continue;
                    }
                    let ok = matches!(name, "value" | "limit" | "entity") || name.starts_with("prop:") || name.strip_prefix("key:").is_some_and(|k| known(k.split('=').next().unwrap()));
                    assert!(ok, "{}: <{ph}> in {t}", p.id);
                    for f in parts {
                        assert!(crate::expr::FILTERS.contains(&f), "{}: filter {f}", p.id);
                    }
                }
            }
            for g in p.gadgets {
                match g.run {
                    Run::Rest { output, .. } => {
                        crate::expr::parse_rules(output).unwrap_or_else(|e| panic!("{}: {e}", g.id(p)));
                    }
                    Run::Native(n) => assert!(crate::native::NAMES.contains(&n.split(':').next().unwrap()), "{n}"),
                }
            }
        }
    }
}
