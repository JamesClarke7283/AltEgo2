//! Hosts, networks and domain records.

use crate::model::*;

pub const PROVIDERS: &[&Provider] = &[
    &INTERNETDB, &SHODAN, &CENSYS, &SECURITYTRAILS, &WHOISXML, &IPINFO, &IPWHOIS, &MAXMIND, &DNSDB, &DOMAINTOOLS,
    &PEERINGDB, &HOSTIO, &BUILTWITH, &ZOOMEYE, &ZETALYTICS, &SILENTPUSH, &CRIMINALIP, &CYMRU, &HACKERTARGET, &GOOGLEMAPS, &GEOSPY,
];

const INTERNETDB: Provider = Provider {
    id: "internetdb",
    name: "Shodan InternetDB",
    about: "Open ports of an address and vulnerability details. Free, no key.",
    site: "https://internetdb.shodan.io/",
    base: "https://internetdb.shodan.io",
    gadgets: &[
        rest("Open ports", "IPv4Address", "/<value>", "ports -> Port"),
        rest("Known vulnerabilities", "IPv4Address", "/<value>", "vulns -> CVE"),
        rest("Host names", "IPv4Address", "/<value>", "hostnames -> DNSName"),
        rest("Software identifiers (CPE)", "IPv4Address", "/<value>", "cpes -> CPE"),
        rest("Tags", "IPv4Address", "/<value>", "tags -> Tag"),
        rest("Vulnerability details", "CVE", "https://cvedb.shodan.io/cve/<value|upper>", ". : cve_id -> @self | CVSS=cvss | Exploit Probability=epss | Known Exploited=kev | Ransomware=ransomware_campaign | Published=published_time | Notes=summary"),
        rest("Affected products (CPE)", "CVE", "https://cvedb.shodan.io/cve/<value|upper>", "cpes -> CPE"),
        rest("References", "CVE", "https://cvedb.shodan.io/cve/<value|upper>", "references -> URL"),
        rest("Vulnerabilities in this product", "CPE Software", "https://cvedb.shodan.io/cves?product=<value|cpe_product|lower>&limit=<limit>", "cves[] : cve_id -> CVE | Severity=cvss | Published=published_time | Notes=summary"),
    ],
    ..Provider::NEW
};

const HITS: &str = "matches[] : ip_str -> IPv4Address | Owner=org | Country=location.country_name | ASN=asn | Notes='Port {port} {product} {version}'";
const SHODAN: Provider = Provider {
    id: "shodan",
    name: "Shodan",
    about: "Internet-wide scans: services, banners, certificates and DNS.",
    site: "https://account.shodan.io/",
    base: "https://api.shodan.io",
    query: "key=<key:api_key>",
    keys: &[key("api_key", "API key")],
    gadgets: &[
        rest("Host details", "IPv4Address IPv6Address", "/shodan/host/<value>", ". : ip_str -> @self | Owner=org | ISP=isp | ASN=asn | Country=country_name | OS=os | Last Update=last_update | Open Ports=ports"),
        rest("Open ports", "IPv4Address IPv6Address", "/shodan/host/<value>", "data[] : port -> Port | Protocol=transport | Service='{product} {version}'"),
        rest("Services", "IPv4Address IPv6Address", "/shodan/host/<value>", "data[] : product -> Service | Port=port | Version=version | Banner=data"),
        rest("Banners", "IPv4Address IPv6Address", "/shodan/host/<value>", "data[] : data -> Banner | Service=product | Port=port"),
        rest("Banner hashes", "IPv4Address IPv6Address", "/shodan/host/<value>", "data[] : hash -> Hash | Algorithm='Shodan banner' | Notes='Port {port}'"),
        rest("Page hashes", "IPv4Address IPv6Address", "/shodan/host/<value>", "data[] : http.html_hash -> Hash | Algorithm='Shodan HTML' | Notes='Port {port}'"),
        rest("Certificates", "IPv4Address IPv6Address", "/shodan/host/<value>", "data[].ssl.cert : subject.CN -> X509Certificate | Issuer=issuer.O | Serial Number=serial | Valid From=issued | Valid To=expires"),
        rest("Certificate hashes and serials", "IPv4Address IPv6Address", "/shodan/host/<value>", "data[].ssl.cert.fingerprint.sha1 -> SSLCertificateHash | Algorithm='SHA-1' ; data[].ssl.cert.serial -> SSLCertificateSerial"),
        rest("ETags", "IPv4Address IPv6Address", "/shodan/host/<value>", "data[].http.headers.ETag -> ETag"),
        rest("JARM fingerprints", "IPv4Address IPv6Address", "/shodan/host/<value>", "data[].ssl.jarm -> JARMFingerprint"),
        rest("Known vulnerabilities", "IPv4Address IPv6Address", "/shodan/host/<value>", "vulns -> CVE"),
        rest("Host names and domains", "IPv4Address IPv6Address", "/shodan/host/<value>", "hostnames -> DNSName ; domains -> Domain"),
        rest("Owner and location", "IPv4Address IPv6Address", "/shodan/host/<value>", "org -> Organization ; isp -> ISP ; asn -> AS ; . : '{city} {country_name}' -> Location | City=city | Country=country_name | Latitude=latitude | Longitude=longitude"),
        rest("GPS position", "IPv4Address IPv6Address", "/shodan/host/<value>", ". : latitude -> GPS | Longitude=longitude"),
        rest("Tags", "IPv4Address IPv6Address", "/shodan/host/<value>", "tags -> Tag"),
        rest("IP address", "DNSName Domain", "/dns/resolve?hostnames=<value|host>", "[] -> IPv4Address"),
        rest("Host names", "IPv4Address", "/dns/reverse?ips=<value>", "[] -> DNSName"),
        rest("Subdomains", "Domain", "/dns/domain/<value|domain>", "data[] : '{subdomain}.<value|domain>' -> DNSName | Record Type=type | Value=value"),
        rest("DNS records", "Domain", "/dns/domain/<value|domain>", "data[type=A].value -> IPv4Address ; data[type=AAAA].value -> IPv6Address ; data[type=MX].value -> MXRecord ; data[type=NS].value -> NSRecord ; data[type=CNAME].value -> DNSName ; data[type=TXT].value -> Phrase"),
        rest("Subdomains with history", "Domain", "/dns/domain/<value|domain>?history=true", "data[] : '{subdomain}.<value|domain>' -> DNSName | Record Type=type | Value=value | Notes=last_seen"),
        rest("Hosts under this name", "Domain DNSName", "/shodan/host/search?query=hostname:<value|host>", HITS),
        rest("Hosts in this netblock", "Netblock", "/shodan/host/search?query=net:<value>", HITS),
        rest("Hosts in this AS", "AS", "/shodan/host/search?query=asn:AS<value|digits>", HITS),
        rest("Hosts of this organization", "Organization", "/shodan/host/search?query=org:<value|phrase>", HITS),
        rest("Hosts with this vulnerability", "CVE", "/shodan/host/search?query=vuln:<value>", HITS),
        rest("Hosts sharing this hash", "Hash", "/shodan/host/search?query=hash:<value>", HITS),
        rest("Hosts sharing this page", "Hash", "/shodan/host/search?query=http.html_hash:<value>", HITS),
        rest("Hosts sharing this SSH key", "Hash", "/shodan/host/search?query=ssh.fingerprint:<value|phrase>", HITS),
        rest("Hosts using this certificate", "SSLCertificateHash", "/shodan/host/search?query=ssl.cert.fingerprint:<value>", HITS),
        rest("Hosts using this certificate serial", "SSLCertificateSerial", "/shodan/host/search?query=ssl.cert.serial:<value>", HITS),
        rest("Hosts with this JARM", "JARMFingerprint", "/shodan/host/search?query=ssl.jarm:<value>", HITS),
        rest("Hosts running this", "Service Software", "/shodan/host/search?query=product:<value|phrase>", HITS),
        rest("Hosts with this tag", "Tag", "/shodan/host/search?query=tag:<value>", HITS),
        rest("Hosts with this port open", "Port", "/shodan/host/search?query=port:<value|digits>", HITS),
        rest("Hosts near this point", "GPS", "/shodan/host/search?query=geo:<value>,<prop:Longitude>,5", HITS),
        rest("Hosts showing this text", "Phrase Banner", "/shodan/host/search?query=<value|phrase>", HITS),
        rest("Custom Shodan query", "Phrase", "/shodan/host/search?query=<value>", HITS),
    ],
    ..Provider::NEW
};

const CENSYS_HITS: &str = "result.hits[].host_v1.resource : ip -> IPv4Address | Owner=autonomous_system.name | Country=location.country | ASN=autonomous_system.asn";
const CENSYS: Provider = Provider {
    id: "censys",
    name: "Censys",
    about: "Hosts, services and certificates from the Censys Platform.",
    site: "https://platform.censys.io/",
    base: "https://api.platform.censys.io/v3/global",
    headers: &[("Authorization", "Bearer <key:token>"), ("X-Organization-ID", "<key:org_id>")],
    keys: &[key("token", "Personal access token"), key("org_id", "Organization ID").plain().optional()],
    gadgets: &[
        rest("Host details", "IPv4Address IPv6Address", "/asset/host/<value>", "result.resource : ip -> @self | Owner=autonomous_system.name | ASN=autonomous_system.asn | Country=location.country | OS=operating_system.product | Services=service_count"),
        rest("Services", "IPv4Address IPv6Address", "/asset/host/<value>", "result.resource.services[] : protocol -> Service | Port=port | Banner=banner ; result.resource.services[].port -> Port"),
        rest("Software", "IPv4Address IPv6Address", "/asset/host/<value>", "result.resource.services[].software[] : product -> Software | Vendor=vendor | Version=version ; result.resource.operating_system.product -> Software"),
        rest("AS and netblock", "IPv4Address IPv6Address", "/asset/host/<value>", "result.resource.autonomous_system : 'AS{asn}' -> AS | Description=name ; result.resource.autonomous_system.bgp_prefix -> Netblock"),
        rest("Location", "IPv4Address IPv6Address", "/asset/host/<value>", "result.resource.location : '{city} {country}' -> Location | City=city | Country=country | Latitude=coordinates.latitude | Longitude=coordinates.longitude"),
        rest("Host names", "IPv4Address IPv6Address", "/asset/host/<value>", "result.resource.dns.reverse_dns.names -> DNSName ; result.resource.dns.names -> DNSName"),
        rest("Certificate details", "Hash SSLCertificateHash", "/asset/certificate/<value>", "result.resource.parsed : subject_dn -> X509Certificate | Issuer=issuer_dn | Serial Number=serial_number | Valid From=validity_period.not_before | Valid To=validity_period.not_after ; result.resource.names -> DNSName"),
        rest("Hosts under this name", "Domain DNSName", r#"POST /search/query << {"query":"host.dns.names: \"<value|host>\"","page_size":100}"#, CENSYS_HITS),
        rest("Hosts with this port open", "Port", r#"POST /search/query << {"query":"host.services.port: <value|digits>","page_size":100}"#, CENSYS_HITS),
        rest("Hosts running this", "Service Software", r#"POST /search/query << {"query":"host.services.software.product: \"<value>\"","page_size":100}"#, CENSYS_HITS),
        rest("Hosts with this banner", "Banner", r#"POST /search/query << {"query":"host.services.banner: \"<value>\"","page_size":100}"#, CENSYS_HITS),
        rest("Hosts sharing this banner hash", "Hash", r#"POST /search/query << {"query":"host.services.banner_hash_sha256: \"<value>\"","page_size":100}"#, CENSYS_HITS),
        rest("Hosts with this JARM", "JARMFingerprint", r#"POST /search/query << {"query":"host.services.jarm.fingerprint: \"<value>\"","page_size":100}"#, CENSYS_HITS),
        rest("Hosts using this certificate", "Hash SSLCertificateHash", r#"POST /search/query << {"query":"host.services.cert.fingerprint_sha256: \"<value>\"","page_size":100}"#, CENSYS_HITS),
        rest("Hosts in this AS", "AS", r#"POST /search/query << {"query":"host.autonomous_system.asn: <value|digits>","page_size":100}"#, CENSYS_HITS),
        rest("Custom Censys query", "Phrase", r#"POST /search/query << {"query":"<value>","page_size":100}"#, CENSYS_HITS),
    ],
    ..Provider::NEW
};

const SECURITYTRAILS: Provider = Provider {
    id: "securitytrails",
    name: "SecurityTrails",
    about: "Current and historical DNS and WHOIS.",
    site: "https://securitytrails.com/app/account/credentials",
    base: "https://api.securitytrails.com/v1",
    headers: &[("APIKEY", "<key:api_key>")],
    keys: &[key("api_key", "API key")],
    gadgets: &[
        rest("Subdomains", "Domain", "/domain/<value|domain>/subdomains?children_only=false", "subdomains[] : '{.}.<value|domain>' -> DNSName"),
        rest("Current DNS records", "Domain DNSName", "/domain/<value|host>", "current_dns.a.values[].ip -> IPv4Address ; current_dns.aaaa.values[].ipv6 -> IPv6Address ; current_dns.mx.values[].hostname -> MXRecord ; current_dns.ns.values[].nameserver -> NSRecord ; current_dns.soa.values[].email -> EmailAddress ; current_dns.txt.values[].value -> Phrase"),
        rest("Past IP addresses", "Domain DNSName", "/history/<value|host>/dns/a", "records[] : values[].ip -> IPv4Address | Owner=organizations | Notes='{first_seen} to {last_seen}'"),
        rest("Past mail servers", "Domain", "/history/<value|domain>/dns/mx", "records[] : values[].host -> MXRecord | Notes='{first_seen} to {last_seen}'"),
        rest("Past name servers", "Domain", "/history/<value|domain>/dns/ns", "records[] : values[].nameserver -> NSRecord | Notes='{first_seen} to {last_seen}'"),
        rest("Past WHOIS contacts", "Domain", "/history/<value|domain>/whois", "result.items[].contact[] : email -> EmailAddress ; result.items[].contact[] : name -> Person ; result.items[].contact[] : organization -> Organization ; result.items[].contact[] : telephone -> PhoneNumber"),
        rest("Current WHOIS contacts", "Domain", "/domain/<value|domain>/whois", "contacts[] : email -> EmailAddress | Notes=type ; contacts[] : name -> Person | Notes=type ; contacts[] : organization -> Organization ; contacts[] : telephone -> PhoneNumber"),
        rest("Associated domains", "Domain", "/domain/<value|domain>/associated", "records[] : hostname -> Domain"),
        rest("Domains using this mail server", "MXRecord", r#"POST /domains/list << {"filter":{"mx":"<value>"}}"#, "records[] : hostname -> Domain"),
        rest("Domains using this name server", "NSRecord", r#"POST /domains/list << {"filter":{"ns":"<value>"}}"#, "records[] : hostname -> Domain"),
        rest("Names seen on this address", "IPv4Address IPv6Address", r#"POST /domains/list << {"filter":{"ipv4":"<value>"}}"#, "records[] : hostname -> DNSName"),
        rest("Names seen in this netblock", "Netblock", "/ips/nearby/<value|net>", "blocks[].hostnames -> DNSName"),
        rest("Domains registered with this address", "EmailAddress", r#"POST /domains/list << {"filter":{"whois_email":"<value>"}}"#, "records[] : hostname -> Domain"),
        rest("Domains of this company", "Organization", r#"POST /domains/list << {"filter":{"whois_organization":"<value>"}}"#, "records[] : hostname -> Domain"),
        rest("Domains registered with this number", "PhoneNumber", r#"POST /domains/list << {"filter":{"whois_telephone":"<value>"}}"#, "records[] : hostname -> Domain"),
        rest("SSL certificates", "Domain", "/domain/<value|domain>/ssl", "records[] : subject.common_name -> X509Certificate | Issuer=issuer.common_name | Serial Number=serial_number ; records[].dns_names -> DNSName"),
        rest("Netblocks of this organization", "Domain", "/company/<value|domain>/associated-ips", "record.associated_ips[] : cidr -> Netblock"),
    ],
    ..Provider::NEW
};

/// One gadget per contact and field would only repeat this request; these
/// return every field of one contact.
const WHOISXML: Provider = Provider {
    id: "whoisxml",
    name: "WhoisXML API",
    about: "Parsed WHOIS, history and reverse lookups.",
    site: "https://user.whoisxmlapi.com/products",
    keys: &[key("api_key", "API key")],
    gadgets: &[
        rest("WHOIS record", "Domain IPv4Address", W, "WhoisRecord : domainName -> WHOISRecord | Registrar=registrarName | Registrant='{registrant.name} {registrant.organization}' | Created=createdDate | Expires=expiresDate"),
        rest("Registrant", "Domain IPv4Address", W, "WhoisRecord.registrant : name -> Person ; WhoisRecord.registrant : organization -> Organization ; WhoisRecord.registrant : email -> EmailAddress ; WhoisRecord.registrant : telephone -> PhoneNumber ; WhoisRecord.registrant : '{street1} {city} {postalCode} {country}' -> Location | City=city | Country=country"),
        rest("Administrative contact", "Domain IPv4Address", W, "WhoisRecord.administrativeContact : name -> Person ; WhoisRecord.administrativeContact : organization -> Organization ; WhoisRecord.administrativeContact : email -> EmailAddress ; WhoisRecord.administrativeContact : telephone -> PhoneNumber ; WhoisRecord.administrativeContact : '{street1} {city} {postalCode} {country}' -> Location | City=city | Country=country"),
        rest("Technical contact", "Domain IPv4Address", W, "WhoisRecord.technicalContact : name -> Person ; WhoisRecord.technicalContact : organization -> Organization ; WhoisRecord.technicalContact : email -> EmailAddress ; WhoisRecord.technicalContact : telephone -> PhoneNumber ; WhoisRecord.technicalContact : '{street1} {city} {postalCode} {country}' -> Location | City=city | Country=country"),
        rest("Registrar", "Domain", W, "WhoisRecord.registrarName -> Company ; WhoisRecord.customField1Value -> URL ; WhoisRecord.contactEmail -> EmailAddress"),
        rest("Name servers", "Domain", W, "WhoisRecord.nameServers.hostNames -> NSRecord ; WhoisRecord.nameServers.ips -> IPv4Address"),
        rest("Past WHOIS records", "Domain", r#"POST https://whois-history.whoisxmlapi.com/api/v1 << {"apiKey":"<key:api_key>","domainName":"<value|domain>","mode":"purchase"}"#, "records[] : '{domainName} {audit.updatedDate}' -> WHOISRecord | Registrar=registrarName | Registrant='{registrantContact.name} {registrantContact.organization}' | Created=createdDateISO8601 | Expires=expiresDateISO8601 ; records[].registrantContact.email -> EmailAddress"),
        rest("Domains in current WHOIS", "EmailAddress Person Organization PhoneNumber Phrase", r#"POST https://reverse-whois.whoisxmlapi.com/api/v2 << {"apiKey":"<key:api_key>","searchType":"current","mode":"purchase","basicSearchTerms":{"include":["<value>"]}}"#, "domainsList -> Domain"),
        rest("Domains in past WHOIS", "EmailAddress Person Organization PhoneNumber Phrase", r#"POST https://reverse-whois.whoisxmlapi.com/api/v2 << {"apiKey":"<key:api_key>","searchType":"historic","mode":"purchase","basicSearchTerms":{"include":["<value>"]}}"#, "domainsList -> Domain"),
        rest("Subdomains", "Domain", "https://subdomains.whoisxmlapi.com/api/v1?apiKey=<key:api_key>&domainName=<value|domain>", "result.records[] : domain -> DNSName"),
        rest("Host names on this address", "IPv4Address", "https://reverse-ip.whoisxmlapi.com/api/v1?apiKey=<key:api_key>&ip=<value>", "result[] : name -> DNSName"),
        rest("Domains using this mail server", "MXRecord", "https://reverse-mx.whoisxmlapi.com/api/v1?apiKey=<key:api_key>&mx=<value>", "result[] : name -> Domain"),
        rest("Domains using this name server", "NSRecord", "https://reverse-ns.whoisxmlapi.com/api/v1?apiKey=<key:api_key>&ns=<value>", "result[] : name -> Domain"),
        rest("Location", "IPv4Address IPv6Address", "https://ip-geolocation.whoisxmlapi.com/api/v1?apiKey=<key:api_key>&ipAddress=<value>", "location : '{city} {region} {country}' -> Location | City=city | Country=country | Latitude=lat | Longitude=lng ; isp -> ISP"),
        rest("Verify this address", "EmailAddress", "https://emailverification.whoisxmlapi.com/api/v3?apiKey=<key:api_key>&emailAddress=<value>", ". : emailAddress -> @self | Verified=smtpCheck | Disposable=disposableCheck | Free Provider=freeCheck | Catch-all=catchAllCheck"),
        rest("Contacts on the website", "Domain Website", "https://website-contacts.whoisxmlapi.com/api/v1?apiKey=<key:api_key>&domainName=<value|domain>", "emails[].email -> EmailAddress ; phones[].phoneNumber -> PhoneNumber ; companyNames -> Company ; postalAddresses -> Location ; socialLinks[] -> URL"),
        rest("New domains with this name", "Phrase Organization", r#"POST https://brand-alert.whoisxmlapi.com/api/v2 << {"apiKey":"<key:api_key>","mode":"purchase","includeSearchTerms":["<value>"]}"#, "domainsList[] : domainName -> Domain | Notes=action"),
        rest("DNS records", "Domain DNSName", "https://www.whoisxmlapi.com/whoisserver/DNSService?outputFormat=JSON&type=_all&apiKey=<key:api_key>&domainName=<value|host>", "DNSData.dnsRecords[dnsType=A].address -> IPv4Address ; DNSData.dnsRecords[dnsType=AAAA].address -> IPv6Address ; DNSData.dnsRecords[dnsType=MX].target -> MXRecord ; DNSData.dnsRecords[dnsType=NS].target -> NSRecord"),
        rest("Is this domain available?", "Domain", "https://domain-availability.whoisxmlapi.com/api/v1?apiKey=<key:api_key>&domainName=<value|domain>", "DomainInfo : domainName -> @self | Availability=domainAvailability"),
        rest("Netblocks", "IPv4Address IPv6Address", "https://ip-netblocks.whoisxmlapi.com/api/v2?apiKey=<key:api_key>&ip=<value>", NETS),
        rest("AS", "Netblock", "https://ip-netblocks.whoisxmlapi.com/api/v2?apiKey=<key:api_key>&ip=<value|net>&mask=<value|plen>", "result.inetnums[].as : 'AS{asn}' -> AS | Description=name"),
        rest("Netblocks in this AS", "AS", "https://ip-netblocks.whoisxmlapi.com/api/v2?apiKey=<key:api_key>&asn=<value|digits>", NETS),
        rest("AS owner", "AS", "https://ip-netblocks.whoisxmlapi.com/api/v2?apiKey=<key:api_key>&asn=<value|digits>", "result.inetnums[].org : name -> Company | Country=country | Notes=address"),
        rest("Netblocks of this organization", "Organization", "https://ip-netblocks.whoisxmlapi.com/api/v2?apiKey=<key:api_key>&org[]=<value>", NETS),
        rest("Same name under other endings", "Domain", r#"POST https://domains-subdomains-discovery.whoisxmlapi.com/api/v1 << {"apiKey":"<key:api_key>","domains":{"include":["<value|sld>.*"]}}"#, "domainsList -> Domain"),
    ],
    ..Provider::NEW
};
const W: &str = "https://www.whoisxmlapi.com/whoisserver/WhoisService?outputFormat=JSON&apiKey=<key:api_key>&domainName=<value|host>";

const NETS: &str = "result.inetnums[] : inetnum -> Netblock | Owner=org.name | Country=country | Notes='{netname} AS{as.asn}'";

const IPINFO: Provider = Provider {
    id: "ipinfo",
    name: "IPinfo",
    about: "Location, owner and privacy flags of an address.",
    site: "https://ipinfo.io/account/token",
    base: "https://ipinfo.io",
    query: "token=<key:token>",
    keys: &[key("token", "Access token").optional()],
    gadgets: &[
        rest("Address details", "IPv4Address IPv6Address", "/<value>/json", ". : ip -> @self | Owner=org | Country=country | City=city | Region=region | Hostname=hostname | Timezone=timezone | Anycast=anycast"),
        rest("Location", "IPv4Address IPv6Address", "/<value>/json", ". : '{city} {region} {country}' -> Location | City=city | Country=country"),
        rest("Host name and owner", "IPv4Address IPv6Address", "/<value>/json", "hostname -> DNSName ; org -> Organization"),
        rest("Privacy flags", "IPv4Address IPv6Address", "/<value>/privacy", ". : service -> @self | VPN=vpn | Proxy=proxy | Tor=tor | Hosting=hosting | Relay=relay | Service=service"),
        rest("Domains on this address", "IPv4Address", "/domains/<value>", "domains -> Domain"),
        rest("AS details", "AS", "/AS<value|digits>/json", ". : asn -> @self | Name=name | Country=country | Type=type | Domain=domain | Addresses=num_ips ; name -> Organization ; domain -> Domain"),
        rest("AS netblocks", "AS", "/AS<value|digits>/json", "prefixes[] : netblock -> Netblock | Owner=name | Country=country"),
    ],
    ..Provider::NEW
};

const IPWHOIS: Provider = Provider {
    id: "ipwhois",
    name: "ipwho.is",
    about: "Free address location without a key.",
    site: "https://ipwhois.io/documentation",
    base: "https://ipwho.is",
    gadgets: &[
        rest("City and country", "IPv4Address IPv6Address", "/<value>", ". : '{city} {country}' -> City | Region=region | Country=country | Latitude=latitude | Longitude=longitude"),
        rest("Country", "IPv4Address IPv6Address", "/<value>", ". : country -> Country | Country Code=country_code | Capital=capital"),
        rest("AS and provider", "IPv4Address IPv6Address", "/<value>", "connection : 'AS{asn}' -> AS | Description=org ; connection.isp -> ISP ; connection.domain -> Domain"),
        rest("Location of this network", "Netblock", "/<value|net>", ". : '{city} {country}' -> Location | City=city | Country=country | Latitude=latitude | Longitude=longitude"),
    ],
    ..Provider::NEW
};

const MM: &str = "/city/<value>";
const MAXMIND: Provider = Provider {
    id: "maxmind",
    name: "MaxMind GeoIP",
    about: "Address location and provider from the GeoIP web service.",
    site: "https://www.maxmind.com/en/accounts/current/license-key",
    base: "https://geoip.maxmind.com/geoip/v2.1",
    basic: Some(("<key:account_id>", "<key:license_key>")),
    keys: &[key("account_id", "Account ID").plain(), key("license_key", "License key")],
    gadgets: &[
        rest("Country", "IPv4Address IPv6Address", "/country/<value>", "country : names.en -> Country | Country Code=iso_code"),
        rest("City", "IPv4Address IPv6Address", MM, ". : city.names.en -> City | Region=subdivisions[0].names.en | Country=country.names.en | Latitude=location.latitude | Longitude=location.longitude"),
        rest("GPS position", "IPv4Address IPv6Address", MM, "location : latitude -> GPS | Longitude=longitude | Accuracy='{accuracy_radius} km'"),
        rest("Postal code", "IPv4Address IPv6Address", MM, "postal.code -> Phrase | Notes='Postal code'"),
        rest("Provider and organization", "IPv4Address IPv6Address", MM, "traits.isp -> ISP ; traits.organization -> Organization ; traits.domain -> Domain"),
        rest("AS", "IPv4Address IPv6Address", MM, "traits : 'AS{autonomous_system_number}' -> AS | Description=autonomous_system_organization"),
        rest("Netblock", "IPv4Address IPv6Address", MM, "traits.network -> Netblock"),
    ],
    ..Provider::NEW
};

const DNSDB_NAMES: &str = "[] : obj.rrname -> DNSName | Record Type=obj.rrtype | Value=obj.rdata | Notes='{obj.time_last}'";
const DNSDB: Provider = Provider {
    id: "dnsdb",
    name: "Farsight DNSDB",
    about: "Passive DNS history, by DomainTools.",
    site: "https://www.domaintools.com/products/farsight-dnsdb/",
    base: "https://api.dnsdb.info/dnsdb/v2/lookup",
    headers: &[("X-API-Key", "<key:api_key>"), ("Accept", "application/x-ndjson")],
    query: "limit=500",
    keys: &[key("api_key", "API key")],
    gadgets: &[
        rest("Past IPv4 addresses", "DNSName Domain", "/rrset/name/<value|host>/A", "[].obj.rdata -> IPv4Address"),
        rest("Past IPv6 addresses", "DNSName Domain", "/rrset/name/<value|host>/AAAA", "[].obj.rdata -> IPv6Address"),
        rest("Past mail servers", "DNSName Domain EmailAddress", "/rrset/name/<value|host>/MX", "[].obj.rdata -> MXRecord"),
        rest("Past name servers", "DNSName Domain", "/rrset/name/<value|host>/NS", "[].obj.rdata -> NSRecord"),
        rest("Past SOA records", "DNSName Domain", "/rrset/name/<value|host>/SOA", "[].obj.rdata -> Phrase | Source='SOA'"),
        rest("Past SRV records", "DNSName Domain", "/rrset/name/<value|host>/SRV", "[].obj.rdata -> Phrase | Source='SRV'"),
        rest("Past TXT records", "DNSName Domain", "/rrset/name/<value|host>/TXT", "[].obj.rdata -> Phrase | Source='TXT'"),
        rest("All past records", "DNSName Domain URL", "/rrset/name/<value|host>", "[] : obj.rdata -> Phrase | Source=obj.rrtype"),
        rest("Names under this one", "DNSName Domain", "/rrset/name/%2A.<value|host>", DNSDB_NAMES),
        rest("Names under this one with IPv4", "DNSName Domain", "/rrset/name/%2A.<value|host>/A", DNSDB_NAMES),
        rest("Names under this one with IPv6", "DNSName Domain", "/rrset/name/%2A.<value|host>/AAAA", DNSDB_NAMES),
        rest("Aliases under this name", "DNSName Domain", "/rrset/name/%2A.<value|host>/CNAME", DNSDB_NAMES),
        rest("Same name under other endings", "Domain DNSName Phrase", "/rrset/name/<value|sld>.%2A", DNSDB_NAMES),
        rest("Names that pointed here", "IPv4Address IPv6Address", "/rdata/ip/<value>", DNSDB_NAMES),
        rest("Names that pointed into this netblock", "Netblock", "/rdata/ip/<value|net>,<value|plen>", DNSDB_NAMES),
        rest("Domains that used this mail server", "MXRecord", "/rdata/name/<value>/MX", "[].obj.rrname -> Domain"),
        rest("Domains that used this name server", "NSRecord", "/rdata/name/<value>/NS", "[].obj.rrname -> Domain"),
        rest("Records with this value", "DNSName Domain", "/rdata/name/<value|host>", DNSDB_NAMES),
    ],
    ..Provider::NEW
};

const DOMAINTOOLS: Provider = Provider {
    id: "domaintools",
    name: "DomainTools",
    about: "WHOIS, history and reverse lookups. Rows starting with “Iris” need Iris Investigate.",
    site: "https://account.domaintools.com/my-account/",
    base: "https://api.domaintools.com",
    query: "api_username=<key:user>&api_key=<key:api_key>",
    keys: &[key("user", "API username").plain(), key("api_key", "API key")],
    gadgets: &[
        rest("Domain profile", "Domain", "/v1/<value|domain>", "response.registrant.name -> Organization ; response.server.ip_address -> IPv4Address ; response.name_servers[].server -> NSRecord ; response.registration : registrar -> Company | Notes='Registrar, created {created}, expires {expires}'"),
        rest("WHOIS record", "Domain IPv4Address", "/v1/<value|host>/whois/parsed", "response : record_source -> WHOISRecord | Registrar=parsed_whois.registrar.name | Registrant=registrant | Created=registration.created | Expires=registration.expires ; response.parsed_whois.contacts[] : email -> EmailAddress ; response.parsed_whois.contacts[] : name -> Person ; response.parsed_whois.contacts[] : org -> Organization ; response.parsed_whois.contacts[] : phone -> PhoneNumber"),
        rest("Past WHOIS records", "Domain", "/v1/<value|domain>/whois/history", "response.history[] : '{date} {whois.registrant}' -> WHOISRecord | Registrar=whois.registration.registrar | Registrant=whois.registrant | Created=whois.registration.created"),
        rest("Past IP addresses", "Domain", "/v1/<value|domain>/hosting-history", "response.ip_history[] : post_ip -> IPv4Address | Notes=actiondate"),
        rest("Past registrars", "Domain", "/v1/<value|domain>/hosting-history", "response.registrar_history[] : registrar -> Company | Notes=date_lastchecked"),
        rest("Past name servers", "Domain", "/v1/<value|domain>/hosting-history", "response.nameserver_history[] : post_mns -> NSRecord | Notes=actiondate"),
        rest("Domains sharing this host", "Domain", "/v1/<value|domain>/reverse-ip", "response.ip_addresses[].domain_names -> Domain"),
        rest("Domains on this address", "IPv4Address", "/v1/<value>/reverse-ip", "response.ip_addresses.domain_names -> Domain ; response.ip_addresses[].domain_names -> Domain"),
        rest("Domains using this name server", "NSRecord", "/v1/<value|domain>/name-server-domains", "response.primary_domains -> Domain ; response.secondary_domains -> Domain"),
        rest("Domains in current WHOIS", "EmailAddress Person Organization Phrase", "/v1/reverse-whois?mode=purchase&scope=current&terms=<value>", "response.domains -> Domain"),
        rest("Domains in past WHOIS", "EmailAddress Person Organization Phrase", "/v1/reverse-whois?mode=purchase&scope=historic&terms=<value>", "response.domains -> Domain"),
        rest("Risk score", "Domain", "/v1/risk?domain=<value|domain>", "response : domain -> @self | Risk Score=risk_score | Risk Components=components[].name"),
        rest("Iris: Profile and risk", "Domain", "/v1/iris-investigate/?domain=<value|domain>", "response.results[] : domain -> @self | Risk Score=domain_risk.risk_score | Risk Components=domain_risk.components[].name | Active=active | Created=create_date.value | Expires=expiration_date.value"),
        rest("Iris: IP addresses", "Domain", "/v1/iris-investigate/?domain=<value|domain>", "response.results[].ip[] : address.value -> IPv4Address | Country=country_code.value | Owner=isp.value ; response.results[].ip[].isp.value -> ISP ; response.results[].ip[].asn[] : 'AS{value}' -> AS"),
        rest("Iris: Mail servers", "Domain", "/v1/iris-investigate/?domain=<value|domain>", "response.results[].mx[] : host.value -> MXRecord | Priority=priority"),
        rest("Iris: Name servers", "Domain", "/v1/iris-investigate/?domain=<value|domain>", "response.results[].name_server[] : host.value -> NSRecord"),
        rest("Iris: Contacts", "Domain", "/v1/iris-investigate/?domain=<value|domain>", "response.results[].registrant_contact : name.value -> Person ; response.results[].registrant_contact : org.value -> Organization ; response.results[].registrant_contact : phone.value -> PhoneNumber ; response.results[].registrant_contact.email[].value -> EmailAddress ; response.results[].admin_contact.email[].value -> EmailAddress ; response.results[].technical_contact.email[].value -> EmailAddress"),
        rest("Iris: Registrant and registrar", "Domain", "/v1/iris-investigate/?domain=<value|domain>", "response.results[].registrant_name.value -> Person ; response.results[].registrant_org.value -> Organization ; response.results[].registrar.value -> Company"),
        rest("Iris: SOA and SSL email addresses", "Domain", "/v1/iris-investigate/?domain=<value|domain>", "response.results[].soa_email[].value -> EmailAddress | Source='SOA' ; response.results[].ssl_info[].email[].value -> EmailAddress | Source='SSL'"),
        rest("Iris: SSL certificates", "Domain", "/v1/iris-investigate/?domain=<value|domain>", "response.results[].ssl_info[] : hash.value -> SSLCertificateHash | Algorithm='SHA-1' | Notes=subject.value ; response.results[].ssl_info[].organization.value -> Organization"),
        rest("Iris: Tracking codes", "Domain", "/v1/iris-investigate/?domain=<value|domain>", "response.results[].google_analytics.value -> UniqueIdentifier | Kind='Google Analytics' ; response.results[].adsense.value -> UniqueIdentifier | Kind='Google AdSense'"),
        rest("Iris: Redirect target", "Domain", "/v1/iris-investigate/?domain=<value|domain>", "response.results[].redirect_domain.value -> Domain ; response.results[].redirect.value -> URL"),
        rest("Iris: Domains on this address", "IPv4Address", "/v1/iris-investigate/?ip=<value>", IRIS_DOMAINS),
        rest("Iris: Domains with this address in WHOIS", "EmailAddress", "/v1/iris-investigate/?email=<value>", IRIS_DOMAINS),
        rest("Iris: Domains with this SSL address", "EmailAddress", "/v1/iris-investigate/?ssl_email=<value>", IRIS_DOMAINS),
        rest("Iris: Domains of this registrant", "Person", "/v1/iris-investigate/?registrant=<value>", IRIS_DOMAINS),
        rest("Iris: Domains of this organization", "Organization", "/v1/iris-investigate/?registrant_org=<value>", IRIS_DOMAINS),
        rest("Iris: Domains at this registrar", "Company", "/v1/iris-investigate/?registrar=<value>", IRIS_DOMAINS),
        rest("Iris: Domains with this organization on SSL", "Organization", "/v1/iris-investigate/?ssl_org=<value>", IRIS_DOMAINS),
        rest("Iris: Domains using this certificate", "SSLCertificateHash Hash", "/v1/iris-investigate/?ssl_hash=<value>", IRIS_DOMAINS),
        rest("Iris: Domains using this mail server", "MXRecord", "/v1/iris-investigate/?mailserver_host=<value>", IRIS_DOMAINS),
        rest("Iris: Domains using this name server", "NSRecord", "/v1/iris-investigate/?nameserver_host=<value>", IRIS_DOMAINS),
        rest("Iris: Domains redirecting here", "Domain", "/v1/iris-investigate/?redirect_domain=<value>", IRIS_DOMAINS),
        rest("Iris: Domains with this Analytics code", "UniqueIdentifier", "/v1/iris-investigate/?google_analytics=<value>", IRIS_DOMAINS),
        rest("Iris: Domains with this AdSense code", "UniqueIdentifier", "/v1/iris-investigate/?adsense=<value>", IRIS_DOMAINS),
        rest("Iris: Domains in this Iris search", "Phrase Hash", "/v1/iris-investigate/?search_hash=<value>", IRIS_DOMAINS),
    ],
    ..Provider::NEW
};

const IRIS_DOMAINS: &str = "response.results[] : domain -> Domain | Registrar=registrar.value | Created=create_date.value | Notes='Risk {domain_risk.risk_score}'";
const PEERINGDB: Provider = Provider {
    id: "peeringdb",
    name: "PeeringDB",
    about: "Networks, exchanges and data centres. A free key raises the limits.",
    site: "https://www.peeringdb.com/profile",
    base: "https://www.peeringdb.com/api",
    headers: &[("Authorization", "Api-Key <key:api_key>")],
    keys: &[key("api_key", "API key").optional()],
    gadgets: &[
        rest("Network details", "AS", "/net?asn=<value|digits>", "data[] : name -> @self | Name=name | Website=website | Type=info_type | Traffic=info_traffic | Policy=policy_general | IPv4 Prefixes=info_prefixes4 | Exchanges=ix_count | Facilities=fac_count"),
        rest("Organization", "AS", "/org?asn=<value|digits>", "data[] : name -> Organization | Domain=website | Country=country | Notes='{address1} {city}'"),
        rest("Websites", "AS", "/net?asn=<value|digits>", "data[] : website -> URL | Title='Company website' ; data[] : url_stats -> URL | Title='Traffic statistics' ; data[] : policy_url -> URL | Title='Peering policy' ; data[] : looking_glass -> URL | Title='Looking glass'"),
        rest("Contacts", "AS", "/net?depth=2&asn=<value|digits>", "data[].poc_set[] : email -> EmailAddress | Notes='{role} {name}' ; data[].poc_set[] : phone -> PhoneNumber | Notes='{role} {name}' ; data[].poc_set[] : name -> Person | Notes=role"),
        rest("Exchanges it is present at", "AS", "/netixlan?asn=<value|digits>", "data[] : name -> Organization | Notes='Internet exchange, {speed} Mbit/s'"),
        rest("Addresses at exchanges", "AS", "/netixlan?asn=<value|digits>", "data[] : ipaddr4 -> IPv4Address | Notes=name ; data[] : ipaddr6 -> IPv6Address | Notes=name"),
        rest("Data centres it is present in", "AS", "/netfac?local_asn=<value|digits>", "data[] : name -> Office | City=city | Country=country | Notes='Data centre'"),
        rest("Networks of this organization", "Organization", "/net?name__contains=<value>", "data[] : 'AS{asn}' -> AS | Description=name"),
        rest("Organizations with this name", "Organization Phrase", "/org?name__contains=<value>", "data[] : name -> Organization | Domain=website | Country=country"),
        rest("Exchanges with this name", "Organization Phrase", "/ix?name__contains=<value>", "data[] : name -> Organization | Domain=website | Country=country | Notes='Internet exchange'"),
        rest("Exchanges in this city", "City", "/ix?city=<value>", "data[] : name -> Organization | Domain=website | Country=country | Notes='Internet exchange'"),
        rest("Data centres in this city", "City", "/fac?city=<value>", "data[] : name -> Office | Address=address1 | City=city | Country=country | Latitude=latitude | Longitude=longitude"),
        rest("Networks at this exchange", "Organization", "/netixlan?name__contains=<value>&limit=500", "data[] : 'AS{asn}' -> AS | Description=name"),
        rest("Networks in this data centre", "Office", "/netfac?name__contains=<value>&limit=500", "data[] : 'AS{local_asn}' -> AS"),
    ],
    ..Provider::NEW
};

const HOSTIO: Provider = Provider {
    id: "hostio",
    name: "Host.io",
    about: "Relations between domains.",
    site: "https://host.io/dashboard",
    base: "https://host.io/api",
    query: "limit=100&token=<key:token>",
    keys: &[key("token", "API token")],
    gadgets: &[
        rest("Site details", "Domain", "/full/<value|domain>", "web : title -> WebTitle | URL=url ; web.email -> EmailAddress ; web.googleanalytics -> UniqueIdentifier | Kind='Google Analytics' ; web.adsense -> UniqueIdentifier | Kind='Google AdSense' ; web.twitter -> AffiliationTwitter | Username=web.twitter ; web.facebook -> AffiliationFacebook | Username=web.facebook ; dns.a -> IPv4Address ; dns.mx -> MXRecord ; dns.ns -> NSRecord ; web.links -> Domain"),
        rest("Sites linking here", "Domain", "/domains/backlinks/<value|domain>", "domains -> Domain"),
        rest("Sites redirecting here", "Domain", "/domains/redirects/<value|domain>", "domains -> Domain"),
        rest("Domains on this address", "IPv4Address", "/domains/ip/<value>", "domains -> Domain"),
        rest("Domains using this name server", "NSRecord", "/domains/ns/<value|domain>", "domains -> Domain"),
        rest("Domains using this mail server", "MXRecord", "/domains/mx/<value|domain>", "domains -> Domain"),
        rest("Domains in this AS", "AS", "/domains/asn/AS<value|digits>", "domains -> Domain"),
        rest("Sites with this Analytics code", "UniqueIdentifier", "/domains/googleanalytics/<value>", "domains -> Domain"),
        rest("Sites with this AdSense code", "UniqueIdentifier", "/domains/adsense/<value>", "domains -> Domain"),
        rest("Sites with this address", "EmailAddress", "/domains/email/<value>", "domains -> Domain"),
    ],
    ..Provider::NEW
};

const BUILTWITH: Provider = Provider {
    id: "builtwith",
    name: "BuiltWith",
    about: "Site technology and sites that share identifiers.",
    site: "https://api.builtwith.com/",
    base: "https://api.builtwith.com",
    keys: &[key("api_key", "API key")],
    gadgets: &[
        rest("Technologies", "Website URL Domain", "/v21/api.json?KEY=<key:api_key>&LOOKUP=<value|host>", "Results[].Result.Paths[].Technologies[] : Name -> BuiltWithTechnology | Category=Tag | Notes='{Description}'"),
        rest("Contacts", "Website Domain", "/v21/api.json?KEY=<key:api_key>&LOOKUP=<value|host>", "Results[].Meta : CompanyName -> Company ; Results[].Meta.Emails -> EmailAddress ; Results[].Meta.Telephones -> PhoneNumber ; Results[].Meta.Social -> URL ; Results[].Meta.Names[] : Name -> Person | Notes=Level"),
        rest("Shared identifiers", "Website Domain", "/rv4/api.json?KEY=<key:api_key>&LOOKUP=<value|host>", "Relationships[].Identifiers[] : Value -> UniqueIdentifier | Kind=Type"),
        rest("Related websites", "Website Domain", "/rv4/api.json?KEY=<key:api_key>&LOOKUP=<value|host>", "Relationships[].Identifiers[] : Matches[].Domain -> Website | Notes='Shares {Type} {Value}'"),
        rest("Sites using this identifier", "UniqueIdentifier", "/tag1/api.json?KEY=<key:api_key>&LOOKUP=<value>", "[].Value.Matches[].Domain -> Website ; [] : Domain -> Website"),
        rest("Sites using this technology", "BuiltWithTechnology", "/lists12/api.json?KEY=<key:api_key>&TECH=<value>", "Results[] : D -> Website"),
        rest("Domains of this company", "Organization", "/ctu3/api.json?KEY=<key:api_key>&COMPANY=<value>", "[] : Domain -> Domain | Notes=CompanyName"),
    ],
    ..Provider::NEW
};

const ZOOMEYE: Provider = Provider {
    id: "zoomeye",
    name: "ZoomEye",
    about: "Internet-wide scans by Knownsec.",
    site: "https://www.zoomeye.ai/profile",
    base: "https://api.zoomeye.ai/v2",
    headers: &[("API-KEY", "<key:api_key>")],
    keys: &[key("api_key", "API key")],
    gadgets: &[
        rest("Services on this address", "IPv4Address", r#"POST /search << {"qbase64":"<value|q_ip|b64>","pagesize":100}"#, "data[] : port -> Port | Service='{service} {product}' ; data[] : domain -> DNSName"),
        rest("Hosts under this domain", "Domain", r#"POST /search << {"qbase64":"<value|domain|q_domain|b64>","pagesize":100}"#, "data[] : ip -> IPv4Address | Notes='{hostname} port {port}'"),
        rest("Custom ZoomEye query", "Phrase", r#"POST /search << {"qbase64":"<value|b64>","pagesize":100}"#, "data[] : ip -> IPv4Address | Notes='{hostname} port {port} {product}'"),
    ],
    ..Provider::NEW
};

const ZETALYTICS: Provider = Provider {
    id: "zetalytics",
    name: "ZETAlytics Massive Passive",
    about: "Passive DNS and malware traffic.",
    site: "https://zetalytics.com/",
    base: "https://zonecruncher.com/api/v1",
    query: "token=<key:token>",
    keys: &[key("token", "API token")],
    gadgets: &[
        rest("Names on this address", "IPv4Address IPv6Address", "/ip?q=<value>", "results[] : qname -> DNSName | Notes='{date} {last_seen}'"),
        rest("Names in this netblock", "Netblock", "/ip?q=<value>", "results[] : qname -> DNSName | Notes=last_seen"),
        rest("Subdomains", "Domain DNSName", "/subdomains?q=<value|host>", "results[] : hostname -> DNSName"),
        rest("Past IPv4 addresses", "Domain DNSName", "/domain2ip?q=<value|host>", "results[] : value -> IPv4Address | Notes=last_seen"),
        rest("Past IPv6 addresses", "Domain DNSName", "/domain2aaaa?q=<value|host>", "results[] : value -> IPv6Address | Notes=last_seen"),
        rest("Past mail servers", "Domain DNSName", "/domain2mx?q=<value|host>", "results[] : value -> MXRecord | Notes=last_seen"),
        rest("Past name servers", "Domain DNSName", "/domain2ns?q=<value|host>", "results[] : value -> NSRecord | Notes=last_seen"),
        rest("WHOIS email addresses", "Domain DNSName", "/domain2whois?q=<value|host>", "results[] : emails -> EmailAddress"),
        rest("Malware traffic", "Domain DNSName", "/domain2malwarehttp?q=<value|host>", "results[] : md5 -> Hash | Algorithm='MD5' ; results[] : uri -> URL"),
        rest("Malware using this address", "IPv4Address", "/ip2malwaredns?q=<value>", "results[] : md5 -> Hash | Algorithm='MD5' | Notes=domain"),
        rest("Domains this sample contacted", "Hash", "/hash2malwaredns?q=<value>", "results[] : domain -> Domain ; results[] : ip -> IPv4Address"),
        rest("Domains with this address", "EmailAddress", "/email_address?q=<value>", "results[] : d -> Domain"),
        rest("Domains using this mail server", "MXRecord", "/mx2domain?q=<value>", "results[] : domain -> Domain"),
        rest("Domains using this name server", "NSRecord", "/ns2domain?q=<value>", "results[] : domain -> Domain"),
    ],
    ..Provider::NEW
};

const SILENTPUSH: Provider = Provider {
    id: "silentpush",
    name: "Silent Push",
    about: "Infrastructure tracking and risk scores.",
    site: "https://explore.silentpush.com/",
    base: "https://api.silentpush.com/api/v1/merge-api/explore",
    headers: &[("X-API-KEY", "<key:api_key>")],
    keys: &[key("api_key", "API key")],
    gadgets: &[
        rest("Risk score", "Domain", "/domain/riskscore/<value|host>", "response : domain -> @self | Risk Score=sp_risk_score"),
        rest("Certificates", "Domain", "/domain/certificates/<value|host>", "response.domain_certificates[] : cert_index -> X509Certificate | Issuer=issuer | Serial Number=serial_number | Valid From=not_before | Valid To=not_after ; response.domain_certificates[].domains -> DNSName"),
        rest("IPv4 addresses", "Domain DNSName", "/padns/lookup/query/a/<value|host>", "response.records[] : answer -> IPv4Address | Notes='{first_seen} to {last_seen}'"),
        rest("IPv6 addresses", "Domain DNSName", "/padns/lookup/query/aaaa/<value|host>", "response.records[] : answer -> IPv6Address | Notes='{first_seen} to {last_seen}'"),
        rest("Name servers", "Domain DNSName", "/padns/lookup/query/ns/<value|host>", "response.records[] : answer -> NSRecord | Notes='{first_seen} to {last_seen}'"),
        rest("Mail servers", "Domain DNSName", "/padns/lookup/query/mx/<value|host>", "response.records[] : answer -> MXRecord | Notes='{first_seen} to {last_seen}'"),
        rest("Names on this address", "IPv4Address", "/padns/lookup/answer/a/<value>", "response.records[] : query -> DNSName | Notes='{first_seen} to {last_seen}'"),
        rest("Domains using this name server", "NSRecord", "/padns/lookup/answer/ns/<value>", "response.records[] : query -> Domain | Notes='{first_seen} to {last_seen}'"),
        rest("Address risk and owner", "IPv4Address", "/ipv4/ipv4asn/<value>", "response.ip2asn[] : ip -> @self | Risk Score=sp_risk_score | Reputation=ip_reputation | ASN=asn | Owner=asname | Known Benign=ip_flags.is_proxy ; response.ip2asn[] : 'AS{asn}' -> AS | Description=asname ; response.ip2asn[] : subnet -> Netblock"),
        rest("AS reputation", "AS", "/ipreputation/history/asn/<value|digits>", "response.asn_reputation[] : asn -> @self | Reputation=asn_reputation | Name=asname"),
        rest("AS takedown reputation", "AS", "/takedownreputation/asn/<value|digits>", "response.takedown_reputation : asn -> @self | Takedown Reputation=asn_takedown_reputation"),
        rest("AS numbers of this organization", "Organization", "/padns/lookup/asname/<value>", "response.asns[] : 'AS{asn}' -> AS | Description=asname"),
        rest("Name server reputation", "NSRecord", "/nsreputation/nameserver/<value>", "response.ns_server_reputation : ns_server -> @self | Reputation=ns_server_reputation"),
    ],
    ..Provider::NEW
};

const PLACE: &str = "results[] : formatted_address -> Location | Latitude=geometry.location.lat | Longitude=geometry.location.lng";
const GOOGLEMAPS: Provider = Provider {
    id: "googlemaps",
    name: "Google Maps",
    about: "Geocoding.",
    site: "https://console.cloud.google.com/google/maps-apis/credentials",
    base: "https://maps.googleapis.com/maps/api/geocode/json",
    query: "key=<key:api_key>",
    keys: &[key("api_key", "API key")],
    gadgets: &[
        rest("Clean up this address", "Location", "?address=<value>", PLACE),
        rest("Matching places", "Phrase Organization", "?address=<value>", PLACE),
        rest("Coordinates", "Location", "?address=<value>", "results[].geometry.location : lat -> GPS | Longitude=lng"),
        rest("City", "Location Phrase", "?address=<value>", "results[].address_components[types=locality] : long_name -> City"),
        rest("Country", "Location Phrase", "?address=<value>", "results[].address_components[types=country] : long_name -> Country | Country Code=short_name"),
        rest("Address at this point", "GPS", "?latlng=<value>,<prop:Longitude>", PLACE),
        rest("City at this point", "GPS", "?latlng=<value>,<prop:Longitude>", "results[].address_components[types=locality] : long_name -> City"),
        rest("Country at this point", "GPS", "?latlng=<value>,<prop:Longitude>", "results[].address_components[types=country] : long_name -> Country | Country Code=short_name"),
    ],
    ..Provider::NEW
};

const CIP_REPORTS: &str = "data.reports[] : url -> URL | Title=title | Risk=score | Scanned=reg_dtime | Notes=issue ; data.reports[].technologies[].tech_name -> Software ; data.reports[] : jarm -> JARMFingerprint | Notes=url";
const CRIMINALIP: Provider = Provider {
    id: "criminalip",
    name: "Criminal IP",
    about: "Risk scores, open ports, weaknesses and scanned sites. Searches need a paid plan.",
    site: "https://www.criminalip.io/mypage/information",
    base: "https://api.criminalip.io",
    headers: &[("x-api-key", "<key:api_key>")],
    keys: &[key("api_key", "API key")],
    gadgets: &[
        rest("Risk and owner", "IPv4Address", "/v1/asset/ip/report?full=true&ip=<value>", ". : ip -> @self | Inbound Risk=score.inbound | Outbound Risk=score.outbound | VPN=issues.is_vpn | Proxy=issues.is_proxy | Tor=issues.is_tor | Hosting=issues.is_hosting | Scanner=issues.is_scanner | Owner=whois.data[0].org_name | Country=whois.data[0].org_country_code ; whois.data[] : org_name -> Organization | Country=org_country_code ; whois.data[] : 'AS{as_no}' -> AS | Owner=as_name ; whois.data[] : city -> City | Country=org_country_code | Latitude=latitude | Longitude=longitude"),
        rest("Open ports", "IPv4Address", "/v1/asset/ip/report?full=true&ip=<value>", "port.data[] : open_port_no -> Port | Service=app_name | Version=app_version"),
        rest("Known weaknesses", "IPv4Address", "/v1/asset/ip/report?full=true&ip=<value>", "vulnerability.data[] : cve_id -> CVE | Severity=cvssv3_score | Notes='{app_name} {app_version}'"),
        rest("Connected sites and host names", "IPv4Address", "/v1/asset/ip/report?full=true&ip=<value>", "domain.data[].domain -> Domain ; hostname.data[].domain_name_full -> DNSName"),
        rest("Addresses it protects", "IPv4Address", "/v1/asset/ip/report?full=true&ip=<value>", "protected_ip.data[].ip_address -> IPv4Address"),
        rest("Hosts matching this", "Banner Phrase Software JARMFingerprint", "/v1/banner/search?offset=0&query=<value>", "data.result[] : ip_address -> IPv4Address | Owner=org_name | Country=country_code | ASN=as_name | Notes='Port {open_port_no} {product} {product_version}' ; data.result[].hostname -> DNSName"),
        rest("Exploits for this weakness", "CVE", "/v1/exploit/search?offset=0&query=cve_id:<value|upper>", "data.result[] : title -> Phrase | Type=type | Date=edb_reg_date | Author=author | Source='Exploit code' ; data.result[].cve_id[] -> CVE"),
        rest("Site scans", "Domain DNSName", "/v1/domain/reports?offset=0&query=<value|host>", CIP_REPORTS),
    ],
    ..Provider::NEW
};

const CYMRU: Provider = Provider {
    id: "cymru",
    name: "Team Cymru",
    about: "Which network announces an address, and whether a hash is known malware. Free, no key.",
    site: "https://www.team-cymru.com/ip-asn-mapping",
    gadgets: &[
        native("Network announcing this address", "IPv4Address IPv6Address", "cymru:origin"),
        native("Upstream networks", "IPv4Address", "cymru:peers"),
        native("Network owner", "AS", "cymru:as"),
        native("Known malware check", "Hash", "cymru:hash"),
    ],
    ..Provider::NEW
};

const GEOSPY: Provider = Provider {
    id: "geospy",
    name: "GeoSpy",
    about: "Guesses where an outdoor photo was taken. The picture is sent to GeoSpy. Needs an approved account.",
    site: "https://geospy.ai/",
    base: "https://dev.geospy.ai",
    headers: &[("Authorization", "Bearer <key:api_key>")],
    keys: &[key("api_key", "API key")],
    slow: true,
    gadgets: &[native("Where this photo was taken", "Image", "geospy")],
    ..Provider::NEW
};

const HACKERTARGET: Provider = Provider {
    id: "hackertarget",
    name: "Hacker Target",
    about: "Host names, shared servers and network owners. Free for a few lookups a day; a key raises the limit.",
    site: "https://hackertarget.com/ip-tools/",
    base: "https://api.hackertarget.com",
    keys: &[key("api_key", "API key").optional()],
    gadgets: &[
        native("Host names and addresses", "Domain", "hackertarget:hostsearch"),
        native("Domains on this address", "IPv4Address", "hackertarget:reverseiplookup"),
        native("Domains using this name server", "NSRecord DNSName", "hackertarget:findshareddns"),
        native("Network announcing this address", "IPv4Address", "hackertarget:aslookup"),
        native("Address blocks of this network", "AS", "hackertarget:aslookup"),
        native("Links on this page", "Website URL Domain", "hackertarget:pagelinks"),
    ],
    ..Provider::NEW
};
