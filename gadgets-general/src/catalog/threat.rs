//! Threat intelligence.

use crate::model::*;

pub const PROVIDERS: &[&Provider] = &[
    &VIRUSTOTAL, &OTX, &ABUSEIPDB, &GREYNOISE, &URLHAUS, &HYBRID, &CROWDSEC, &POLYSWARM, &INTEZER, &URLSCAN, &SPAMHAUS, &ALPHAMOUNTAIN,
    &THREATGRID, &ETINTEL, &RECORDEDFUTURE, &CROWDSTRIKE, &MISP, &OPENCTI,
];

const FILES: &str = "data[] : id -> Hash | Algorithm='SHA-256' | Source='VirusTotal' | Notes='{attributes.meaningful_name} {attributes.last_analysis_stats.malicious} detections'";
const VT_DOMAINS: &str = "data[] : id -> Domain";
const VT_NAMES: &str = "data[] : id -> DNSName";
const VT_IPS: &str = "data[] : id -> IPv4Address | Owner=attributes.as_owner | Country=attributes.country | ASN=attributes.asn";
const VT_URLS: &str = "data[] : attributes.url -> URL | Title=attributes.title ; data[] : context_attributes.url -> URL";
const VT_COMMENTS: &str = "data[] : attributes.text -> Phrase | Source='VirusTotal community' | Date=attributes.date ~date";
const VT_CERTS: &str = "data[].attributes : subject.CN -> X509Certificate | Issuer=issuer.CN | Serial Number=serial_number | Valid From=validity.not_before | Valid To=validity.not_after ; data[].attributes.extensions.subject_alternative_name -> DNSName";
const VT_WHOIS: &str = "data[].attributes : registrar_name -> WHOISRecord | Registrar=registrar_name | Registrant='{registrant_name} {registrant_country}' | Created=first_seen_date ~date | Expires=last_updated ~date";
const VT_STATS: &str = "data : id -> @self | Malicious=attributes.last_analysis_stats.malicious | Suspicious=attributes.last_analysis_stats.suspicious | Harmless=attributes.last_analysis_stats.harmless | Reputation=attributes.reputation | Last Analysis=attributes.last_analysis_date ~date | Votes Harmless=attributes.total_votes.harmless | Votes Malicious=attributes.total_votes.malicious";
const VT_CATS: &str = "data.attributes.categories[] -> Tag ; data.attributes.tags -> Tag";

const D: &str = "Domain DNSName";
const VIRUSTOTAL: Provider = Provider {
    id: "virustotal",
    name: "VirusTotal",
    about: "Files, addresses, domains and links. Rows marked “premium” need a paid plan.",
    site: "https://www.virustotal.com/gui/my-apikey",
    base: "https://www.virustotal.com/api/v3",
    headers: &[("x-apikey", "<key:api_key>")],
    keys: &[key("api_key", "API key")],
    gadgets: &[
        rest("Verdict", D, "/domains/<value|host>", VT_STATS),
        rest("Categories and tags", D, "/domains/<value|host>", VT_CATS),
        rest("Last DNS records", D, "/domains/<value|host>", "data.attributes.last_dns_records[type=A].value -> IPv4Address ; data.attributes.last_dns_records[type=AAAA].value -> IPv6Address ; data.attributes.last_dns_records[type=MX].value -> MXRecord ; data.attributes.last_dns_records[type=NS].value -> NSRecord ; data.attributes.last_dns_records[type=CNAME].value -> DNSName ; data.attributes.last_dns_records[type=TXT].value -> Phrase"),
        rest("Last certificate", D, "/domains/<value|host>", "data.attributes.last_https_certificate : subject.CN -> X509Certificate | Issuer=issuer.CN | Serial Number=serial_number | Valid From=validity.not_before | Valid To=validity.not_after ; data.attributes.last_https_certificate.thumbprint -> SSLCertificateHash | Algorithm='SHA-1'"),
        rest("JARM fingerprint", D, "/domains/<value|host>", "data.attributes.jarm -> JARMFingerprint"),
        rest("Registrar", "Domain", "/domains/<value|host>", "data.attributes.registrar -> Company"),
        rest("Past IP addresses", D, "/domains/<value|host>/resolutions?limit=40", "data[].attributes : ip_address -> IPv4Address | Notes=date ~date"),
        rest("Subdomains", D, "/domains/<value|host>/subdomains?limit=40", VT_NAMES),
        rest("Sibling names", D, "/domains/<value|host>/siblings?limit=40", VT_NAMES),
        rest("Parent domain", D, "/domains/<value|host>/parent", "data.id -> Domain"),
        rest("Immediate parent", D, "/domains/<value|host>/immediate_parent", "data.id -> DNSName"),
        rest("Files that contact it", D, "/domains/<value|host>/communicating_files?limit=40", FILES),
        rest("Files that mention it", D, "/domains/<value|host>/referrer_files?limit=40", FILES),
        rest("Certificate history", D, "/domains/<value|host>/historical_ssl_certificates?limit=40", VT_CERTS),
        rest("WHOIS history", D, "/domains/<value|host>/historical_whois?limit=40", VT_WHOIS),
        rest("Community comments", D, "/domains/<value|host>/comments?limit=40", VT_COMMENTS),
        rest("Links on this domain (premium)", D, "/domains/<value|host>/urls?limit=40", VT_URLS),
        rest("Files downloaded from it (premium)", D, "/domains/<value|host>/downloaded_files?limit=40", FILES),
        rest("Look-alike domains (premium)", D, "/intelligence/search?limit=100&query=entity:domain%20fuzzy_domain:<value|host>", VT_DOMAINS),
        rest("Verdict", "IPv4Address IPv6Address", "/ip_addresses/<value>", VT_STATS),
        rest("AS, owner and country", "IPv4Address IPv6Address", "/ip_addresses/<value>", "data.attributes : 'AS{asn}' -> AS | Description=as_owner ; data.attributes.as_owner -> Company ; data.attributes.country -> Country ; data.attributes.network -> Netblock"),
        rest("Tags", "IPv4Address IPv6Address", "/ip_addresses/<value>", VT_CATS),
        rest("Last certificate", "IPv4Address IPv6Address", "/ip_addresses/<value>", "data.attributes.last_https_certificate : subject.CN -> X509Certificate | Issuer=issuer.CN | Serial Number=serial_number | Valid From=validity.not_before | Valid To=validity.not_after"),
        rest("JARM fingerprint", "IPv4Address IPv6Address", "/ip_addresses/<value>", "data.attributes.jarm -> JARMFingerprint"),
        rest("Names seen here", "IPv4Address IPv6Address", "/ip_addresses/<value>/resolutions?limit=40", "data[].attributes : host_name -> DNSName | Notes=date ~date"),
        rest("Files that contact it", "IPv4Address IPv6Address", "/ip_addresses/<value>/communicating_files?limit=40", FILES),
        rest("Files that mention it", "IPv4Address IPv6Address", "/ip_addresses/<value>/referrer_files?limit=40", FILES),
        rest("Certificate history", "IPv4Address IPv6Address", "/ip_addresses/<value>/historical_ssl_certificates?limit=40", VT_CERTS),
        rest("WHOIS history", "IPv4Address IPv6Address", "/ip_addresses/<value>/historical_whois?limit=40", VT_WHOIS),
        rest("Community comments", "IPv4Address IPv6Address", "/ip_addresses/<value>/comments?limit=40", VT_COMMENTS),
        rest("Links on this address (premium)", "IPv4Address IPv6Address", "/ip_addresses/<value>/urls?limit=40", VT_URLS),
        rest("Files downloaded from it (premium)", "IPv4Address IPv6Address", "/ip_addresses/<value>/downloaded_files?limit=40", FILES),
        rest("Domains in this netblock (premium)", "Netblock", "/intelligence/search?limit=100&query=entity:domain%20ip:<value>", VT_DOMAINS),
        rest("Links in this netblock (premium)", "Netblock", "/intelligence/search?limit=100&query=entity:url%20ip:<value>", VT_URLS),
        rest("Verdict", "URL", "/urls/<value|b64url>", VT_STATS),
        rest("Categories and tags", "URL", "/urls/<value|b64url>", VT_CATS),
        rest("Outgoing links", "URL", "/urls/<value|b64url>", "data.attributes.outgoing_links -> URL ; data.attributes.last_final_url -> URL"),
        rest("Content hash", "URL", "/urls/<value|b64url>", "data.attributes.last_http_response_content_sha256 -> Hash | Algorithm='SHA-256'"),
        rest("Tracking codes", "URL", "/urls/<value|b64url>", "data.attributes.trackers[][] : id -> UniqueIdentifier | Source=url"),
        rest("Serving address", "URL", "/urls/<value|b64url>/last_serving_ip_address", "data.id -> IPv4Address"),
        rest("Host", "URL", "/urls/<value|b64url>/network_location", "data[type=domain].id -> DNSName ; data.id -> DNSName"),
        rest("Community comments", "URL", "/urls/<value|b64url>/comments?limit=40", VT_COMMENTS),
        rest("Contacted domains (premium)", "URL", "/urls/<value|b64url>/contacted_domains?limit=40", VT_DOMAINS),
        rest("Contacted addresses (premium)", "URL", "/urls/<value|b64url>/contacted_ips?limit=40", VT_IPS),
        rest("Downloaded files (premium)", "URL", "/urls/<value|b64url>/downloaded_files?limit=40", FILES),
        rest("Files that contact it (premium)", "URL", "/urls/<value|b64url>/communicating_files?limit=40", FILES),
        rest("Files that mention it (premium)", "URL", "/urls/<value|b64url>/referrer_files?limit=40", FILES),
        rest("Redirects to (premium)", "URL", "/urls/<value|b64url>/redirects_to?limit=40", VT_URLS),
        rest("Redirected from (premium)", "URL", "/urls/<value|b64url>/redirecting_urls?limit=40", VT_URLS),
        rest("Links that lead here (premium)", "URL", "/urls/<value|b64url>/referrer_urls?limit=40", VT_URLS),
        rest("Links sharing a tracking code (premium)", "URL", "/urls/<value|b64url>/urls_related_by_tracker_id?limit=40", VT_URLS),
        rest("Verdict", "Hash", "/files/<value>", VT_STATS),
        rest("File details", "Hash", "/files/<value>", "data.attributes : meaningful_name -> @self | File Name=meaningful_name | File Type=type_description | Size=size | First Seen=first_submission_date ~date | Signer=signature_info.signers | Magic=magic ; data.attributes.names -> File"),
        rest("Other hashes", "Hash", "/files/<value>", "data.attributes.md5 -> Hash | Algorithm='MD5' ; data.attributes.sha1 -> Hash | Algorithm='SHA-1' ; data.attributes.sha256 -> Hash | Algorithm='SHA-256' ; data.attributes.vhash -> Hash | Algorithm='vhash' ; data.attributes.ssdeep -> Hash | Algorithm='ssdeep' ; data.attributes.pe_info.imphash -> Hash | Algorithm='imphash'"),
        rest("Metadata", "Hash", "/files/<value>", "data.attributes.exiftool : FileType -> @self | Company=CompanyName | Product=ProductName | Description=FileDescription | Original Name=OriginalFileName | Compiled=TimeStamp"),
        rest("Malware names", "Hash", "/files/<value>", "data.attributes.popular_threat_classification.popular_threat_name[] : value -> MalwareFamily | Notes='{count} engines' ; data.attributes.popular_threat_classification.popular_threat_category[].value -> Tag"),
        rest("Engine detections", "Hash", "/files/<value>", "data.attributes.last_analysis_results[] : result -> MalwareSignature | Engine=engine_name"),
        rest("Tags", "Hash", "/files/<value>", VT_CATS),
        rest("YARA rules", "Hash", "/files/<value>", "data.attributes.crowdsourced_yara_results[] : rule_name -> MalwareSignature | Engine='YARA' | Rule=ruleset_name | Notes=description"),
        rest("Sigma rules", "Hash", "/files/<value>", "data.attributes.sigma_analysis_results[] : rule_title -> MalwareSignature | Engine='Sigma' | Notes=rule_description"),
        rest("IDS rules", "Hash", "/files/<value>", "data.attributes.crowdsourced_ids_results[] : rule_msg -> MalwareSignature | Engine='IDS' | Rule=rule_id"),
        rest("Attack techniques", "Hash", "/files/<value>/behaviour_mitre_trees", "data[].tactics[].techniques[] : name -> AttackPattern | ATT&CK ID=id"),
        rest("Contacted domains", "Hash", "/files/<value>/contacted_domains?limit=40", VT_DOMAINS),
        rest("Contacted addresses", "Hash", "/files/<value>/contacted_ips?limit=40", VT_IPS),
        rest("Contacted links", "Hash", "/files/<value>/contacted_urls?limit=40", VT_URLS),
        rest("Files inside", "Hash", "/files/<value>/bundled_files?limit=40", FILES),
        rest("Dropped files", "Hash", "/files/<value>/dropped_files?limit=40", "data[] : id -> Hash | Algorithm='SHA-256' | Source='VirusTotal'"),
        rest("Files that run it", "Hash", "/files/<value>/execution_parents?limit=40", FILES),
        rest("Programs that contain it", "Hash", "/files/<value>/pe_resource_parents?limit=40", FILES),
        rest("Community comments", "Hash", "/files/<value>/comments?limit=40", VT_COMMENTS),
        rest("Similar files (premium)", "Hash", "/files/<value>/similar_files?limit=40", FILES),
        rest("Archives that contain it (premium)", "Hash", "/files/<value>/compressed_parents?limit=40", FILES),
        rest("Locked files inside (premium)", "Hash", "/files/<value>/ciphered_bundled_files?limit=40", FILES),
        rest("Files with it appended (premium)", "Hash", "/files/<value>/overlay_parents?limit=40", FILES),
        rest("Captures that contain it (premium)", "Hash", "/files/<value>/pcap_parents?limit=40", FILES),
        rest("Carbon Black children (premium)", "Hash", "/files/<value>/carbonblack_children?limit=40", FILES),
        rest("Carbon Black parents (premium)", "Hash", "/files/<value>/carbonblack_parents?limit=40", FILES),
        rest("Email attachments (premium)", "Hash", "/files/<value>/email_attachments?limit=40", FILES),
        rest("Emails that carry it (premium)", "Hash", "/files/<value>/email_parents?limit=40", FILES),
        rest("Domains written in it (premium)", "Hash", "/files/<value>/embedded_domains?limit=40", VT_DOMAINS),
        rest("Addresses written in it (premium)", "Hash", "/files/<value>/embedded_ips?limit=40", VT_IPS),
        rest("Links written in it (premium)", "Hash", "/files/<value>/embedded_urls?limit=40", VT_URLS),
        rest("Domains it was served from (premium)", "Hash", "/files/<value>/itw_domains?limit=40", VT_DOMAINS),
        rest("Links it was served from (premium)", "Hash", "/files/<value>/itw_urls?limit=40", VT_URLS),
        rest("Search", "Phrase Hash URL", "/search?query=<value>", "data[type=file].id -> Hash ; data[type=domain].id -> Domain ; data[type=ip_address].id -> IPv4Address ; data[type=url].attributes.url -> URL ; data[type=comment].attributes.text -> Phrase"),
        rest("Intelligence search (premium)", "Phrase", "/intelligence/search?limit=100&query=<value>", "data[type=file].id -> Hash ; data[type=domain].id -> Domain ; data[type=ip_address].id -> IPv4Address ; data[type=url].attributes.url -> URL"),
        rest("Files with this name (premium)", "File", "/intelligence/search?limit=100&query=name:<value|phrase>", FILES),
        rest("Files with this detection (premium)", "Malware MalwareFamily MalwareSignature", "/intelligence/search?limit=100&query=engines:<value|phrase>", FILES),
        rest("Hosts with this JARM (premium)", "JARMFingerprint", "/intelligence/search?limit=100&query=entity:ip%20jarm:<value>", VT_IPS),
        rest("Comments by this user", "Alias", "/users/<value>/comments?limit=40", VT_COMMENTS),
    ],
    ..Provider::NEW
};

const PDNS: &str = "passive_dns[record_type=A] : address -> IPv4Address | Country=flag_title | ASN=asn | Notes='{hostname}, {first} to {last}'";
const RELATED: &str = "related[] : domain -> Domain | Notes='Same {related_type}: {related}'";
const OTX: Provider = Provider {
    id: "otx",
    name: "AlienVault OTX",
    about: "Community threat reports and passive DNS. The key is free.",
    site: "https://otx.alienvault.com/settings",
    base: "https://otx.alienvault.com/api/v1",
    headers: &[("X-OTX-API-KEY", "<key:api_key>")],
    keys: &[key("api_key", "API key")],
    gadgets: &[
        rest("Threat reports", "Domain", "/indicators/domain/<value|host>/general", PULSES),
        rest("Past IP addresses", "Domain", "/indicators/domain/<value|domain>/passive_dns", PDNS),
        rest("Subdomains", "Domain", "/indicators/domain/<value|domain>/passive_dns", "passive_dns[] : hostname -> DNSName | Record Type=record_type | Value=address"),
        rest("AS numbers", "Domain", "/indicators/domain/<value|domain>/passive_dns", "passive_dns[] : asn -> AS"),
        rest("Malware samples", "Domain", "/indicators/domain/<value|domain>/malware", MALWARE),
        rest("Known links", "Domain", "/indicators/domain/<value|domain>/url_list?limit=100", URLS),
        rest("WHOIS record", "Domain", "/indicators/domain/<value|domain>/whois", "data[] : value -> Phrase | Source=name"),
        rest("Domains sharing WHOIS details", "Domain", "/indicators/domain/<value|domain>/whois", RELATED),
        rest("Location", "Domain", "/indicators/domain/<value|domain>/geo", GEO),
        rest("Service banners", "Domain", "/indicators/domain/<value|domain>/http_scans", SCANS),
        rest("Past IP addresses", "DNSName", "/indicators/hostname/<value|host>/passive_dns", PDNS),
        rest("Known links", "DNSName", "/indicators/hostname/<value|host>/url_list?limit=100", URLS),
        rest("Malware samples", "DNSName", "/indicators/hostname/<value|host>/malware", MALWARE),
        rest("Threat reports", "IPv4Address", "/indicators/IPv4/<value>/general", PULSES),
        rest("Names seen here", "IPv4Address", "/indicators/IPv4/<value>/passive_dns", "passive_dns[] : hostname -> DNSName | Record Type=record_type | Notes='{first} to {last}'"),
        rest("Malware samples", "IPv4Address", "/indicators/IPv4/<value>/malware", MALWARE),
        rest("Known links", "IPv4Address", "/indicators/IPv4/<value>/url_list?limit=100", URLS),
        rest("Location and AS", "IPv4Address", "/indicators/IPv4/<value>/geo", GEO),
        rest("Service banners and ports", "IPv4Address", "/indicators/IPv4/<value>/http_scans", SCANS),
        rest("Names seen here", "IPv6Address", "/indicators/IPv6/<value>/passive_dns", "passive_dns[] : hostname -> DNSName | Notes='{first} to {last}'"),
        rest("Threat reports", "Hash", "/indicators/file/<value>/general", PULSES),
        rest("Sample analysis", "Hash", "/indicators/file/<value>/analysis", "analysis.info.results : sha256 -> @self | File Type=file_type | Size=filesize | MD5=md5 | SHA-1=sha1 | SSDEEP=ssdeep ; analysis.plugins.cuckoo.result.network.domains[].domain -> Domain ; analysis.plugins.cuckoo.result.network.hosts[].ip -> IPv4Address ; analysis.plugins.clamav.results.detection -> MalwareSignature"),
        rest("Threat reports", "CVE", "/indicators/cve/<value|upper>/general", PULSES),
        rest("Threat reports", "URL", "/indicators/url/<value>/general", PULSES),
        rest("Matching threat reports", "Phrase Malware MalwareFamily", "/search/pulses?limit=50&q=<value>", "results[] : name -> Incident | Date=created | Notes=description | Pulse ID=id"),
        rest("Indicators in this report", "Incident", "/pulses/<prop:Pulse ID>/indicators?limit=200", "results[type=domain].indicator -> Domain ; results[type=hostname].indicator -> DNSName ; results[type=IPv4].indicator -> IPv4Address ; results[type=URL].indicator -> URL ; results[type=CVE].indicator -> CVE ; results[type=email].indicator -> EmailAddress ; results[type=FileHash-SHA256].indicator -> Hash ; results[type=FileHash-MD5].indicator -> Hash ; results[type=FileHash-SHA1].indicator -> Hash"),
    ],
    ..Provider::NEW
};
const PULSES: &str = "pulse_info.pulses[] : name -> Incident | Date=created | Notes=description | Pulse ID=id";
const MALWARE: &str = "data[] : hash -> Hash | Source='AlienVault OTX' | Notes='{detections.avast} {detections.msdefender}'";
const URLS: &str = "url_list[] : url -> URL | Status Code=httpcode | Notes=date";
const GEO: &str = ". : '{city} {country_name}' -> Location | City=city | Country=country_name | Latitude=latitude | Longitude=longitude ; . : latitude -> GPS | Longitude=longitude ; asn -> AS";
const SCANS: &str = "data[] : value -> Banner | Service=name | Port=key";

const AIP: &str = "/check?maxAgeInDays=90&verbose&ipAddress=<value>";
const ABUSEIPDB: Provider = Provider {
    id: "abuseipdb",
    name: "AbuseIPDB",
    about: "Abuse reports about addresses.",
    site: "https://www.abuseipdb.com/account/api",
    base: "https://api.abuseipdb.com/api/v2",
    headers: &[("Key", "<key:api_key>")],
    keys: &[key("api_key", "API key")],
    gadgets: &[
        rest("Abuse score", "IPv4Address IPv6Address", AIP, "data : ipAddress -> @self | Abuse Score='{abuseConfidenceScore}%' | Reports=totalReports | Last Report=lastReportedAt | Usage=usageType | Owner=isp | Country=countryName | Tor=isTor"),
        rest("Reports", "IPv4Address IPv6Address", AIP, "data.reports[] : '{reportedAt} {comment}' -> Phrase | Source='AbuseIPDB' | Notes=categories"),
        rest("Report categories", "IPv4Address IPv6Address", AIP, "data.reports[].categories -> Tag | Notes='AbuseIPDB category'"),
        rest("Reporters", "IPv4Address IPv6Address", AIP, "data.reports[] : reporterId -> OnlineIdentifier | Platform='AbuseIPDB' | Notes=reporterCountryName"),
        rest("Provider, domain and host names", "IPv4Address IPv6Address", AIP, "data.isp -> ISP ; data.domain -> Domain ; data.hostnames -> DNSName"),
        rest("Country and usage", "IPv4Address IPv6Address", AIP, "data : countryName -> Country | Country Code=countryCode ; data.usageType -> Tag"),
        rest("Reported addresses in this netblock", "Netblock", "/check-block?maxAgeInDays=30&network=<value>", "data.reportedAddress[] : ipAddress -> IPv4Address | Country=countryCode | Notes='Abuse score {abuseConfidenceScore}%, {numReports} reports'"),
        rest("Report this address as abusive", "IPv4Address IPv6Address", "POST /report << ip=<value>&categories=<prop:Category Numbers>&comment=<prop:Comment>", "data : ipAddress -> @self | Abuse Score='{abuseConfidenceScore}%'").ask(&["Category Numbers", "Comment"]),
    ],
    ..Provider::NEW
};

const GNQL: &str = "data[] : ip -> IPv4Address | Owner=internet_scanner_intelligence.metadata.organization | Country=internet_scanner_intelligence.metadata.source_country | ASN=internet_scanner_intelligence.metadata.asn | Notes=internet_scanner_intelligence.classification";
const GREYNOISE: Provider = Provider {
    id: "greynoise",
    name: "GreyNoise",
    about: "Separates internet background noise from targeted traffic. Only the first row works without a key.",
    site: "https://viz.greynoise.io/account/api-key",
    base: "https://api.greynoise.io/v3",
    headers: &[("key", "<key:api_key>")],
    keys: &[key("api_key", "API key").optional()],
    gadgets: &[
        rest("Quick check", "IPv4Address", "/community/<value>", ". : ip -> @self | Scanner=noise | Common Service=riot | Classification=classification | Actor=name | Last Seen=last_seen"),
        rest("Scanner details", "IPv4Address", "/ip/<value>", "internet_scanner_intelligence : classification -> @self | Classification=classification | Actor=actor | First Seen=first_seen | Last Seen=last_seen | VPN=vpn_service | Tor=tor | Bot=bot"),
        rest("Known business service", "IPv4Address", "/ip/<value>", "business_service_intelligence : name -> Service | Category=category | Trust Level=trust_level | Notes=description"),
        rest("Actor", "IPv4Address", "/ip/<value>", "internet_scanner_intelligence.actor -> Alias | Platform='GreyNoise actor'"),
        rest("Organization and AS", "IPv4Address", "/ip/<value>", "internet_scanner_intelligence.metadata : organization -> Organization ; internet_scanner_intelligence.metadata.asn -> AS ; internet_scanner_intelligence.metadata.rdns -> DNSName"),
        rest("Scanned ports", "IPv4Address", "/ip/<value>", "internet_scanner_intelligence.raw_data.scan[] : port -> Port | Protocol=protocol"),
        rest("Tags", "IPv4Address", "/ip/<value>", "internet_scanner_intelligence.tags[] : name -> Tag | Notes=description"),
        rest("Exploited vulnerabilities", "IPv4Address", "/ip/<value>", "internet_scanner_intelligence.cves -> CVE"),
        rest("Addresses of this actor", "Alias Organization", "/gnql?size=100&query=actor:<value|phrase>", GNQL),
        rest("Addresses with this tag", "Tag", "/gnql?size=100&query=tags:<value|phrase>", GNQL),
        rest("Scanners in this AS", "AS", "/gnql?size=100&query=metadata.asn:AS<value|digits>", GNQL),
        rest("Addresses scanning for this", "CVE", "/gnql?size=100&query=cve:<value|upper>", GNQL),
        rest("Custom GreyNoise query", "Phrase", "/gnql?size=100&query=<value>", GNQL),
    ],
    ..Provider::NEW
};

const UH_URLS: &str = "urls[] : url -> URL | Status Code=url_status | Reporter=reporter | Notes='{threat} {date_added}'";
const UH_PAYLOAD: &str = "POST /payload/ << <value|hashtype>_hash=<value>";
const URLHAUS: Provider = Provider {
    id: "urlhaus",
    name: "URLhaus",
    about: "Links that spread malware, by abuse.ch. The key is free.",
    site: "https://auth.abuse.ch/",
    base: "https://urlhaus-api.abuse.ch/v1",
    headers: &[("Auth-Key", "<key:auth_key>")],
    keys: &[key("auth_key", "Auth-Key")],
    gadgets: &[
        rest("Malware links on this host", "DNSName Domain IPv4Address", "POST /host/ << host=<value|host>", UH_URLS),
        rest("Blocklist status", "DNSName Domain IPv4Address", "POST /host/ << host=<value|host>", ". : host -> @self | URLhaus Links=url_count | First Seen=firstseen | Spamhaus DBL=blacklists.spamhaus_dbl | SURBL=blacklists.surbl"),
        rest("Link details", "URL", "POST /url/ << url=<value>", ". : url -> @self | Status=url_status | Threat=threat | Added=date_added | Reporter=reporter | Tags=tags ; host -> DNSName"),
        rest("Malware served here", "URL", "POST /url/ << url=<value>", "payloads[] : response_sha256 -> Hash | Algorithm='SHA-256' | Source='URLhaus' | Notes='{filename} {signature}' ; payloads[] : response_md5 -> Hash | Algorithm='MD5' | Source='URLhaus' ; payloads[] : signature -> MalwareFamily"),
        rest("Tags", "URL", "POST /url/ << url=<value>", "tags -> Tag"),
        rest("Reporter", "URL", "POST /url/ << url=<value>", "reporter -> Alias | Platform='URLhaus'"),
        rest("Links that served this file", "Hash", UH_PAYLOAD, UH_URLS),
        rest("File details", "Hash", UH_PAYLOAD, ". : sha256_hash -> @self | File Type=file_type | Size=file_size | Signature=signature | First Seen=firstseen | Last Seen=lastseen ; signature -> MalwareFamily ; md5_hash -> Hash | Algorithm='MD5' ; sha256_hash -> Hash | Algorithm='SHA-256'"),
        rest("Links with this tag", "Tag", "POST /tag/ << tag=<value>", UH_URLS),
        rest("Links serving this family", "Malware MalwareFamily", "POST /signature/ << signature=<value>", "urls[] : url -> URL | Status Code=url_status ; urls[] : sha256_hash -> Hash | Algorithm='SHA-256' | Source='URLhaus'"),
    ],
    ..Provider::NEW
};

const HA_OUT: &str = "result[] : sha256 -> Hash | Algorithm='SHA-256' | Source='Hybrid Analysis' | Notes='{submit_name} {verdict} {vx_family}'";
const HYBRID: Provider = Provider {
    id: "hybridanalysis",
    name: "Hybrid Analysis",
    about: "Sandbox reports.",
    site: "https://hybrid-analysis.com/my-account?tab=%23api-key-tab",
    base: "https://hybrid-analysis.com/api/v2",
    headers: &[("api-key", "<key:api_key>")],
    keys: &[key("api_key", "API key")],
    gadgets: &[
        rest("Sandbox verdict", "Hash", "/overview/<value>", ". : sha256 -> @self | Verdict=verdict | Threat Score=threat_score | File Type=type | Family=vx_family | File Name=last_file_name | Analysed=analysis_start_time ; vx_family -> MalwareFamily ; tags -> Tag"),
        rest("Reports for this hash", "Hash", "/search/hash?hash=<value>", "reports[] : id -> InternalIdentifier | System='Hybrid Analysis' | Notes='{verdict} {environment_description}'"),
        rest("Samples that contact it", "Domain DNSName", "POST /search/terms << domain=<value|host>", HA_OUT),
        rest("Samples that contact it", "IPv4Address", "POST /search/terms << host=<value>", HA_OUT),
        rest("Samples that contact it", "URL", "POST /search/terms << url=<value>", HA_OUT),
        rest("Samples of this family", "Malware MalwareFamily", "POST /search/terms << vx_family=<value>", HA_OUT),
        rest("Samples with this name", "File", "POST /search/terms << filename=<value>", HA_OUT),
        rest("Samples with this tag", "Tag Phrase", "POST /search/terms << tag=<value>", HA_OUT),
    ],
    ..Provider::NEW
};

const CROWDSEC: Provider = Provider {
    id: "crowdsec",
    name: "CrowdSec CTI",
    about: "Attacks reported by a community of servers.",
    site: "https://app.crowdsec.net/settings/api-keys",
    base: "https://cti.api.crowdsec.net/v2",
    headers: &[("x-api-key", "<key:api_key>")],
    keys: &[key("api_key", "API key")],
    gadgets: &[
        rest("Reputation", "IPv4Address", "/smoke/<value>", ". : ip -> @self | Reputation=reputation | Confidence=confidence | Threat Score=scores.overall.threat | Total Score=scores.overall.total | First Seen=history.first_seen | Last Seen=history.last_seen | Noise=background_noise"),
        rest("AS, range and host name", "IPv4Address", "/smoke/<value>", ". : 'AS{as_num}' -> AS | Description=as_name ; ip_range -> Netblock ; reverse_dns -> DNSName"),
        rest("Location", "IPv4Address", "/smoke/<value>", "location : '{city} {country}' -> Location | City=city | Country=country | Latitude=latitude | Longitude=longitude"),
        rest("Behaviour", "IPv4Address", "/smoke/<value>", "behaviors[] : label -> TTP | Notes=description"),
        rest("Classification", "IPv4Address", "/smoke/<value>", "classifications.classifications[] : label -> Tag | Notes=description ; classifications.false_positives[] : label -> Tag | Notes='Likely harmless'"),
        rest("Attack scenarios", "IPv4Address", "/smoke/<value>", "attack_details[] : label -> AttackPattern | Notes=description ; mitre_techniques[] : label -> AttackPattern | ATT&CK ID=name"),
        rest("Exploited vulnerabilities", "IPv4Address", "/smoke/<value>", "cves -> CVE"),
        rest("Targeted countries", "IPv4Address", "/smoke/<value>", "target_countries{} -> Country"),
    ],
    ..Provider::NEW
};

const PS: &str = "result[] : sha256 -> Hash | Algorithm='SHA-256' | Source='PolySwarm' | Notes='{filename} score {polyscore}'";
const PS_HASH: &str = "/search/hash/<value|hashtype>?community=default&hash=<value>";
const POLYSWARM: Provider = Provider {
    id: "polyswarm",
    name: "PolySwarm",
    about: "Malware verdicts from many engines.",
    site: "https://polyswarm.network/account/api-keys",
    base: "https://api.polyswarm.network/v3",
    headers: &[("Authorization", "<key:api_key>")],
    keys: &[key("api_key", "API key")],
    gadgets: &[
        rest("Verdict", "Hash", PS_HASH, "result[0] : sha256 -> @self | PolyScore=polyscore | File Name=filename | File Type=mimetype | First Seen=first_seen | Last Scanned=last_scanned"),
        rest("Names and other hashes", "Hash", PS_HASH, "result[0].filename -> File ; result[0].md5 -> Hash | Algorithm='MD5' ; result[0].sha1 -> Hash | Algorithm='SHA-1' ; result[0].sha256 -> Hash | Algorithm='SHA-256'"),
        rest("Engine detections", "Hash", PS_HASH, "result[0].assertions[verdict=yes] : metadata.malware_family -> MalwareSignature | Engine=author_name"),
        rest("Tags and families", "Hash", "/tags/link?hash=<value>", "result.tags -> Tag ; result.families -> MalwareFamily"),
        rest("Addresses, links and techniques", "Hash", "/ioc/<value|hashtype>/<value>?community=default", "result.ips -> IPv4Address ; result.urls -> URL ; result.domains -> Domain ; result.ttps -> TTP"),
        rest("Samples linked to it", "IPv4Address", "/ioc/search?community=default&ip=<value>", "result -> Hash | Source='PolySwarm'"),
        rest("Samples linked to it", "Domain DNSName", "/ioc/search?community=default&domain=<value|host>", "result -> Hash | Source='PolySwarm'"),
        rest("Samples using this technique", "TTP AttackPattern", "/ioc/search?community=default&ttp=<value>", "result -> Hash | Source='PolySwarm'"),
        rest("Search file details", "Phrase", "/search/metadata/query?community=default&query=<value>", PS),
        rest("Past scans of this link", "URL Domain", "/search/url?community=default&url=<value>", "result[] : sha256 -> Hash | Notes='Score {polyscore}, {last_scanned}'"),
    ],
    ..Provider::NEW
};

const INTEZER: Provider = Provider {
    id: "intezer",
    name: "Intezer Analyze",
    about: "Malware families by shared code.",
    site: "https://analyze.intezer.com/account-details",
    base: "https://analyze.intezer.com/api/v2-0",
    oauth: Some(OAuth { token_url: "https://analyze.intezer.com/api/v2-0/get-access-token", form: r#"{"api_key":"<key:api_key>"}"# }),
    keys: &[key("api_key", "API key")],
    gadgets: &[
        rest("Verdict and family", "Hash", "/files/<value>", "result : sha256 -> @self | Verdict=verdict | Detail=sub_verdict | Analysis ID=analysis_id | Family=family_name | Report=analysis_url ; result.family_name -> MalwareFamily"),
        rest("Indicators (needs an Analysis ID)", "Hash", "/analyses/<prop:Analysis ID>/iocs", "result.network[type=ip].ioc -> IPv4Address ; result.network[type=domain].ioc -> Domain ; result.network[type=url].ioc -> URL ; result.files[] : sha256 -> Hash | Algorithm='SHA-256' | Notes='{path} {verdict}'"),
        rest("Techniques (needs an Analysis ID)", "Hash", "/analyses/<prop:Analysis ID>/dynamic-ttps", "result[] : name -> TTP | Tactic=ttp.name | Technique=ttp.ttp | Notes=description"),
        rest("Tags (needs an Analysis ID)", "Hash", "/analyses/<prop:Analysis ID>/metadata", "result.indicators[].name -> Tag ; result.file_type -> Tag"),
    ],
    ..Provider::NEW
};

const SCAN: &str = "/result/<prop:Scan ID>/";
const SCANS_OUT: &str = "results[] : page.url -> URL | Title=page.title | Status Code=page.status | Scan ID=_id | Screenshot=screenshot | Notes='{task.time} {page.ip} {page.asnname}'";
const URLSCAN: Provider = Provider {
    id: "urlscan",
    name: "urlscan.io",
    about: "Recorded page visits. Searching works without a key; rows starting with “From scan” need one.",
    site: "https://urlscan.io/user/profile/",
    base: "https://urlscan.io/api/v1",
    headers: &[("API-Key", "<key:api_key>")],
    keys: &[key("api_key", "API key").optional()],
    gadgets: &[
        rest("Scans of this domain", "Domain DNSName", "/search/?size=<limit>&q=page.domain:<value|host>", SCANS_OUT),
        rest("Scans that contacted it", "Domain DNSName", "/search/?size=<limit>&q=domain:<value|host>", SCANS_OUT),
        rest("Scans of this link", "URL", "/search/?size=<limit>&q=page.url:<value|phrase>", SCANS_OUT),
        rest("Scans that contacted it", "IPv4Address IPv6Address", "/search/?size=<limit>&q=ip:<value|phrase>", SCANS_OUT),
        rest("Domains seen on it", "IPv4Address", "/search/?size=<limit>&q=page.ip:<value|phrase>", "results[] : page.domain -> DNSName | Notes=task.time"),
        rest("Scans that loaded this file", "Hash", "/search/?size=<limit>&q=hash:<value>", SCANS_OUT),
        rest("Scans in this AS", "AS", "/search/?size=<limit>&q=page.asn:AS<value|digits>", SCANS_OUT),
        rest("Matching scans", "Phrase", "/search/?size=<limit>&q=<value>", SCANS_OUT),
        rest("Scan this link (unlisted)", "URL Domain DNSName", r#"POST /scan/ << {"url":"<value>","visibility":"unlisted"}"#, ". : url -> @self | Scan ID=uuid | Report=result"),
        rest("From scan: page details", "URL", SCAN, "page : url -> @self | Server=server | Country=country | Final URL=url | Status=status | Score=score ; page.title -> WebTitle ; page.ip -> IPv4Address ; page.ptr -> DNSName ; page.asn -> AS"),
        rest("From scan: contacted addresses", "URL", SCAN, "lists.ips -> IPv4Address"),
        rest("From scan: contacted domains", "URL", SCAN, "lists.domains -> DNSName"),
        rest("From scan: linked domains", "URL", SCAN, "lists.linkDomains -> DNSName ; data.links[] : href -> URL | Title=text"),
        rest("From scan: requested links", "URL", SCAN, "lists.urls -> URL"),
        rest("From scan: file hashes", "URL", SCAN, "lists.hashes -> Hash | Algorithm='SHA-256' | Source='urlscan.io'"),
        rest("From scan: downloads", "URL", SCAN, "meta.processors.download.data[] : filename -> File | Hash=sha256 | Size=filesize"),
        rest("From scan: AS numbers and countries", "URL", SCAN, "lists.asns -> AS ; lists.countries -> Country"),
        rest("From scan: servers and technology", "URL", SCAN, "lists.servers -> Service ; meta.processors.wappa.data[] : app -> BuiltWithTechnology | Category=categories[].name"),
        rest("From scan: certificates", "URL", SCAN, "lists.certificates[] : subjectName -> X509Certificate | Issuer=issuer | Valid From=validFrom ~date | Valid To=validTo ~date"),
        rest("From scan: cookies", "URL", SCAN, "data.cookies[] : name -> UniqueIdentifier | Kind='Cookie' | Source=domain"),
        rest("From scan: console and globals", "URL", SCAN, "data.console[] : message.text -> Phrase | Source='Console' ; data.globals[] : prop -> Phrase | Source='JavaScript global'"),
        rest("From scan: reverse DNS and ranking", "URL", SCAN, "meta.processors.rdns.data[] : ptr -> DNSName | Value=ip ; meta.processors.umbrella.data[] : hostname -> DNSName | Notes='Umbrella rank {rank}'"),
        rest("From scan: screenshot and page source", "URL", SCAN, "task.screenshotURL -> Image | URL=task.screenshotURL ; task.domURL -> URL | Title='Page source'"),
    ],
    ..Provider::NEW
};

const SPAMHAUS: Provider = Provider {
    id: "spamhaus",
    name: "Spamhaus Intelligence",
    about: "Listing history of addresses and domains.",
    site: "https://portal.spamhaus.com/",
    base: "https://api.spamhaus.org/api/intel",
    oauth: Some(OAuth { token_url: "https://api.spamhaus.org/api/v1/login", form: r#"{"username":"<key:user>","password":"<key:password>","realm":"intel"}"# }),
    keys: &[key("user", "User name").plain(), key("password", "Password")],
    gadgets: &[
        rest("Listing history", "IPv4Address IPv6Address Netblock", "/v1/byobject/cidr/ALL/listed/history/<value|raw>?limit=<limit>", "results[] : '{dataset} {heuristic}' -> Incident | Date=seen ~date | Notes='{botname} {helo}, valid until {valid_until}'"),
        rest("Current listing", "IPv4Address IPv6Address Netblock", "/v1/byobject/cidr/ALL/listed/live/<value|raw>?limit=<limit>", "results[] : '{dataset} {heuristic}' -> Incident | Date=seen ~date | Notes='{botname} {helo}'"),
        rest("Domain reputation", "Domain", "/v2/byobject/domain/<value|domain>", ". : domain -> @self | Score=score | Last Seen=last-seen ~date | Tags=tags | Registrar=whois.registrar | Created=whois.created ~date"),
        rest("Name servers and addresses", "Domain", "/v2/byobject/domain/<value|domain>/ns", "[] : ns -> NSRecord"),
        rest("Address records", "Domain", "/v2/byobject/domain/<value|domain>/a", "[] : ip -> IPv4Address"),
    ],
    ..Provider::NEW
};

const ALPHAMOUNTAIN: Provider = Provider {
    id: "alphamountain",
    name: "alphaMountain",
    about: "Site categories and threat scores.",
    site: "https://www.alphamountain.ai/api/",
    base: "https://api.alphamountain.ai",
    keys: &[key("license", "Licence key")],
    gadgets: &[
        rest("Threat score", "Domain DNSName URL IPv4Address", r#"POST /threat/uri << {"uri":"<value>","license":"<key:license>","version":1,"type":"partner.info"}"#, "threat : score -> @self | Threat Score=score"),
        rest("Categories", "Domain DNSName URL IPv4Address", r#"POST /category/uri << {"uri":"<value>","license":"<key:license>","version":1,"type":"partner.info"}"#, "category : confidence -> @self | Category Numbers=categories | Confidence=confidence"),
    ],
    ..Provider::NEW
};

const TG_OUT: &str = "data.items[].item : sha256 -> Hash | Algorithm='SHA-256' | Source='Threat Grid' | Sample ID=sample | Notes='{filename} score {analysis.threat_score}'";
const THREATGRID: Provider = Provider {
    id: "threatgrid",
    name: "Cisco Secure Malware Analytics",
    about: "Sandbox data, formerly Threat Grid.",
    site: "https://panacea.threatgrid.com/",
    base: "https://<key:host=panacea.threatgrid.com>/api/v2",
    query: "api_key=<key:api_key>",
    keys: &[key("api_key", "API key"), key("host", "Server (default panacea.threatgrid.com)").plain().optional()],
    gadgets: &[
        rest("Samples", "Hash", "/search/submissions?limit=100&q=<value>", TG_OUT),
        rest("Samples that contact it", "Domain DNSName", "/search/submissions?limit=100&term=domain&q=<value|host>", TG_OUT),
        rest("Samples that contact it", "IPv4Address", "/search/submissions?limit=100&term=ip&q=<value>", TG_OUT),
        rest("Samples that contact it", "URL", "/search/submissions?limit=100&term=url&q=<value>", TG_OUT),
        rest("Samples with this tag", "Tag", "/search/submissions?limit=100&term=tag&q=<value>", TG_OUT),
        rest("Samples with this file name or path", "File", "/search/submissions?limit=100&term=path&q=<value>", TG_OUT),
        rest("Samples with this behaviour", "AttackPattern TTP", "/search/submissions?limit=100&term=ioc&q=<value>", TG_OUT),
        rest("Matching samples", "Phrase", "/search/submissions?limit=100&q=<value>", TG_OUT),
        rest("Addresses of this domain", "Domain", "/iocs/feeds/domains?limit=100&domain=<value|domain>", "data.items[] : ips -> IPv4Address"),
        rest("Domains on this address", "IPv4Address", "/iocs/feeds/ips?limit=100&ip=<value>", "data.items[] : domains -> Domain"),
        rest("From sample: score and names", "Hash", "/samples/<prop:Sample ID>/summary", "data : sample -> @self | Threat Score=score | File Name=filename | Status=state | MD5=md5 | SHA-1=sha1 ; data.tags -> Tag ; data.filename -> File"),
        rest("From sample: behaviour", "Hash", "/samples/<prop:Sample ID>/analysis/iocs", "data.items[] : title -> AttackPattern | Tactic=category | Notes='Severity {severity}, confidence {confidence}'"),
        rest("From sample: network", "Hash", "/samples/<prop:Sample ID>/analysis/network_streams", "data.items[] : dst -> IPv4Address | Notes='Port {dst_port} {protocol}' ; data.items[].decoded[].query.query_data -> DNSName"),
        rest("From sample: processes", "Hash", "/samples/<prop:Sample ID>/analysis/processes", "data.items[] : process_name -> File | Path=startup_info.image_pathname ; data.items[].mutants_created -> Phrase | Source='Mutex'"),
        rest("From sample: files it created", "Hash", "/samples/<prop:Sample ID>/analysis/artifacts", "data.items[] : sha256 -> Hash | Algorithm='SHA-256' | Notes=path"),
    ],
    ..Provider::NEW
};

const RF_RISK: &str = "data : entity.name -> @self | Risk Score=risk.score | Criticality=risk.criticalityLabel | Summary=risk.riskSummary | Reasons=risk.evidenceDetails[].rule | First Seen=timestamps.firstSeen | Last Seen=timestamps.lastSeen | Card=intelCard";
const RF_REL: &str = "data.relatedEntities[type=RelatedIpAddress].entities[].entity.name -> IPv4Address ; data.relatedEntities[type=RelatedInternetDomainName].entities[].entity.name -> DNSName ; data.relatedEntities[type=RelatedHash].entities[].entity.name -> Hash ; data.relatedEntities[type=RelatedMalware].entities[].entity.name -> Malware ; data.relatedEntities[type=RelatedMalwareCategory].entities[].entity.name -> MalwareFamily ; data.relatedEntities[type=RelatedCyberVulnerability].entities[].entity.name -> CVE ; data.relatedEntities[type=RelatedThreatActor].entities[].entity.name -> Alias ; data.relatedEntities[type=RelatedAttackVector].entities[].entity.name -> TTP ; data.relatedEntities[type=RelatedEmailAddress].entities[].entity.name -> EmailAddress";
const RF_NOTES: &str = "data.analystNotes[] : attributes.title -> Phrase | Source='Recorded Future note' | Notes=attributes.text | Date=attributes.published";
const RECORDEDFUTURE: Provider = Provider {
    id: "recordedfuture",
    name: "Recorded Future",
    about: "Risk scores, links and analyst notes.",
    site: "https://app.recordedfuture.com/",
    base: "https://api.recordedfuture.com/v2",
    headers: &[("X-RFToken", "<key:token>")],
    keys: &[key("token", "API token")],
    gadgets: &[
        rest("Risk summary", "IPv4Address IPv6Address", "/ip/<value>?fields=entity,risk,timestamps,intelCard", RF_RISK),
        rest("Risk summary", "Domain DNSName NSRecord", "/domain/idn:<value|host>?fields=entity,risk,timestamps,intelCard", RF_RISK),
        rest("Risk summary", "URL", "/url/<value>?fields=entity,risk,timestamps", RF_RISK),
        rest("Risk summary", "Hash", "/hash/<value>?fields=entity,risk,timestamps,intelCard", RF_RISK),
        rest("Risk summary", "CVE", "/vulnerability/<value|upper>?fields=entity,risk,timestamps,intelCard", RF_RISK),
        rest("Related indicators", "IPv4Address IPv6Address", "/ip/<value>?fields=relatedEntities", RF_REL),
        rest("Related indicators", "Domain DNSName NSRecord", "/domain/idn:<value|host>?fields=relatedEntities", RF_REL),
        rest("Related indicators", "Hash", "/hash/<value>?fields=relatedEntities", RF_REL),
        rest("Related indicators", "CVE", "/vulnerability/<value|upper>?fields=relatedEntities", RF_REL),
        rest("Analyst notes", "IPv4Address IPv6Address", "/ip/<value>?fields=analystNotes", RF_NOTES),
        rest("Analyst notes", "Domain DNSName NSRecord", "/domain/idn:<value|host>?fields=analystNotes", RF_NOTES),
        rest("Analyst notes", "Hash", "/hash/<value>?fields=analystNotes", RF_NOTES),
        rest("Analyst notes", "CVE", "/vulnerability/<value|upper>?fields=analystNotes", RF_NOTES),
        rest("Find this malware", "Malware MalwareFamily Phrase", "/malware/search?limit=50&freetext=<value>&fields=entity,intelCard", "data.results[] : entity.name -> Malware | Recorded Future ID=entity.id"),
        rest("Related to this malware", "Malware", "/malware/<prop:Recorded Future ID>?fields=relatedEntities", RF_REL),
        rest("Find this company", "Organization", "/company/search?limit=50&freetext=<value>&fields=entity,risk", "data.results[] : entity.name -> Company | Notes='Risk {risk.score}'"),
        rest("Vulnerabilities of this software", "Software", "/vulnerability/search?limit=50&freetext=<value>&fields=entity,risk", "data.results[] : entity.name -> CVE | Notes='Risk {risk.score}'"),
    ],
    ..Provider::NEW
};

const CS_IND: &str = "/intel/combined/indicators/v1?limit=50&include_relations=true&filter=indicator:'<value>'";
const CS_REL: &str = "resources[].relations[type=ip_address].indicator -> IPv4Address ; resources[].relations[type=domain].indicator -> Domain ; resources[].relations[type=url].indicator -> URL ; resources[].relations[type=email_address].indicator -> EmailAddress ; resources[].relations[type=hash_sha256].indicator -> Hash ; resources[].relations[type=hash_md5].indicator -> Hash ; resources[].relations[type=hash_sha1].indicator -> Hash ; resources[].relations[type=file_name].indicator -> File ; resources[].relations[type=mutex_name].indicator -> Phrase";
const CS_TYPES: &str = "Domain DNSName IPv4Address IPv6Address URL Hash EmailAddress File";
const CROWDSTRIKE: Provider = Provider {
    id: "crowdstrike",
    name: "CrowdStrike Intelligence",
    about: "Actors, reports, indicators and your own devices that met them.",
    site: "https://falcon.crowdstrike.com/api-clients-and-keys/",
    base: "https://<key:host=api.crowdstrike.com>",
    oauth: Some(OAuth { token_url: "https://<key:host=api.crowdstrike.com>/oauth2/token", form: "client_id=<key:client_id>&client_secret=<key:client_secret>" }),
    keys: &[key("client_id", "Client ID").plain(), key("client_secret", "Client secret"), key("host", "Server (default api.crowdstrike.com)").plain().optional()],
    gadgets: &[
        rest("Related indicators", CS_TYPES, CS_IND, CS_REL),
        rest("Attribution", CS_TYPES, CS_IND, "resources[].actors -> Alias | Platform='CrowdStrike actor' ; resources[].malware_families -> MalwareFamily ; resources[].reports -> Phrase | Source='CrowdStrike report' ; resources[].kill_chains -> TTP ; resources[].threat_types -> Tag"),
        rest("Actor details", "Alias Phrase", "/intel/combined/actors/v1?limit=20&q=<value>", "resources[] : name -> Alias | Platform='CrowdStrike actor' | First Seen=first_activity_date ~date | Notes=short_description ; resources[].origins[].value -> Country ; resources[].target_industries[].value -> Industry ; resources[].motivations[].value -> Tag"),
        rest("Indicators of this actor", "Alias", "/intel/combined/indicators/v1?limit=100&filter=actors:'<value>'", "resources[type=ip_address].indicator -> IPv4Address ; resources[type=domain].indicator -> Domain ; resources[type=url].indicator -> URL ; resources[type=hash_sha256].indicator -> Hash ; resources[type=email_address].indicator -> EmailAddress"),
        rest("Reports", "Alias Phrase Malware CVE", "/intel/combined/reports/v1?limit=50&q=<value>", "resources[] : name -> Incident | Date=created_date ~date | Notes=short_description | URL=url"),
        rest("Indicators in this report", "Incident", "/intel/combined/indicators/v1?limit=100&filter=reports:'<value>'", "resources[type=ip_address].indicator -> IPv4Address ; resources[type=domain].indicator -> Domain ; resources[type=url].indicator -> URL ; resources[type=hash_sha256].indicator -> Hash"),
        // These need the Hosts and IOCs scopes rather than Intelligence.
        rest("Your devices that contacted it", "Domain DNSName", "/indicators/queries/devices/v1?limit=100&type=domain&value=<value>", "resources -> Device | Notes='Contacted <value>'"),
        rest("Your devices that contacted it", "IPv4Address", "/indicators/queries/devices/v1?limit=100&type=ipv4&value=<value>", "resources -> Device | Notes='Contacted <value>'"),
        rest("Your devices that ran it", "Hash", "/indicators/queries/devices/v1?limit=100&type=<value|hashtype>&value=<value>", "resources -> Device | Notes='Ran <value>'"),
        rest("Device details", "Device", "/devices/entities/devices/v2?ids=<value>", "resources[] : device_id -> @self | Host Name=hostname | OS=os_version | Type=product_type_desc | Last Seen=last_seen ~date ; resources[].external_ip -> IPv4Address ; resources[].local_ip -> IPv4Address ; resources[].last_login_user -> Alias | Platform='Last sign-in'"),
    ],
    ..Provider::NEW
};

const MISP_EVENTS: &str = r#"POST /events/restSearch << {"returnFormat":"json","limit":50,"value":"<value>"}"#;
const MISP_ONE: &str = r#"POST /events/restSearch << {"returnFormat":"json","limit":5,"eventinfo":"<value>"}"#;
const MISP_ATTRS: &str = "response[].Event.Attribute[type=ip-src].value -> IPv4Address ; response[].Event.Attribute[type=ip-dst].value -> IPv4Address ; response[].Event.Attribute[type=domain].value -> Domain ; response[].Event.Attribute[type=hostname].value -> DNSName ; response[].Event.Attribute[type=url].value -> URL ; response[].Event.Attribute[type=md5].value -> Hash ; response[].Event.Attribute[type=sha1].value -> Hash ; response[].Event.Attribute[type=sha256].value -> Hash ; response[].Event.Attribute[type=email-src].value -> EmailAddress ; response[].Event.Attribute[type=email].value -> EmailAddress ; response[].Event.Attribute[type=filename].value -> File ; response[].Event.Attribute[type=vulnerability].value -> CVE ; response[].Event.Attribute[type=btc].value -> BTCAddress ; response[].Event.Attribute[type=yara].value -> MalwareSignature ; response[].Event.Attribute[type=link].value -> URL";
const MISP_ANY: &str = "Domain DNSName IPv4Address IPv6Address URL Hash EmailAddress File CVE BTCAddress Phrase Alias PhoneNumber";
const MISP: Provider = Provider {
    id: "misp",
    name: "MISP",
    about: "Your own MISP server.",
    site: "https://www.misp-project.org/",
    base: "<key:url>",
    headers: &[("Authorization", "<key:api_key>")],
    keys: &[key("url", "Server address (https://…)").plain(), key("api_key", "Automation key")],
    gadgets: &[
        rest("Events that mention it", MISP_ANY, MISP_EVENTS, "response[].Event : info -> Incident | Date=date | MISP ID=id | Notes=Orgc.name"),
        rest("Tags", MISP_ANY, MISP_EVENTS, "response[].Event.Tag[].name -> Tag"),
        rest("Threat actors", MISP_ANY, MISP_EVENTS, "response[].Event.Galaxy[type=threat-actor].GalaxyCluster[].value -> Alias"),
        rest("Malware and tools", MISP_ANY, MISP_EVENTS, "response[].Event.Galaxy[type=malpedia].GalaxyCluster[].value -> MalwareFamily ; response[].Event.Galaxy[type=mitre-malware].GalaxyCluster[].value -> Malware ; response[].Event.Galaxy[type=mitre-tool].GalaxyCluster[].value -> Software ; response[].Event.Galaxy[type=ransomware].GalaxyCluster[].value -> Malware"),
        rest("Attack techniques", MISP_ANY, MISP_EVENTS, "response[].Event.Galaxy[type=mitre-attack-pattern].GalaxyCluster[] : value -> AttackPattern | Notes=description"),
        rest("Indicators in this event", "Incident", MISP_ONE, MISP_ATTRS),
        rest("Objects in this event", "Incident", MISP_ONE, "response[].Event.Object[] : name -> Phrase | Source='MISP object' | Notes=Attribute[].value"),
        rest("Tags of this event", "Incident", MISP_ONE, "response[].Event.Tag[].name -> Tag"),
        rest("Actors, malware and techniques", "Incident", MISP_ONE, "response[].Event.Galaxy[type=threat-actor].GalaxyCluster[].value -> Alias ; response[].Event.Galaxy[type=mitre-malware].GalaxyCluster[].value -> Malware ; response[].Event.Galaxy[type=malpedia].GalaxyCluster[].value -> MalwareFamily ; response[].Event.Galaxy[type=mitre-attack-pattern].GalaxyCluster[].value -> AttackPattern"),
        rest("Related events", "Incident", MISP_ONE, "response[].Event.RelatedEvent[].Event : info -> Incident | Date=date | MISP ID=id"),
        rest("Events with this tag", "Tag", r#"POST /events/restSearch << {"returnFormat":"json","limit":50,"metadata":true,"tags":["<value>"]}"#, "response[].Event : info -> Incident | Date=date | MISP ID=id"),
    ],
    ..Provider::NEW
};

const CTI_ANY: &str = "Domain DNSName IPv4Address IPv6Address URL Hash EmailAddress File CVE Phrase Alias Organization Person Malware MalwareFamily AttackPattern TTP Incident Location MalwareInfrastructure";
const CTI_FIND: &str = r#"POST /graphql << {"query":"query F($s: String){stixCoreObjects(search:$s, first:50){edges{node{id entity_type created_at representative{main secondary}}}}}","variables":{"s":"<value>"}}"#;
const CTI_LINKS: &str = r#"POST /graphql << {"query":"query L($s: String){stixCoreObjects(search:$s, first:3){edges{node{stixCoreRelationships(first:100){edges{node{relationship_type from{... on StixCoreObject{entity_type representative{main}}} to{... on StixCoreObject{entity_type representative{main}}}}}}}}}}","variables":{"s":"<value>"}}"#;
const CTI_REPORTS: &str = r#"POST /graphql << {"query":"query R($s: String){stixCoreObjects(search:$s, first:3){edges{node{reports(first:50){edges{node{name published description}}} notes(first:50){edges{node{attribute_abstract content}}} opinions(first:50){edges{node{opinion explanation}}}}}}}","variables":{"s":"<value>"}}"#;
const OPENCTI: Provider = Provider {
    id: "opencti",
    name: "OpenCTI",
    about: "Your own OpenCTI server.",
    site: "https://docs.opencti.io/latest/reference/api/",
    base: "<key:url>",
    headers: &[("Authorization", "Bearer <key:token>")],
    keys: &[key("url", "Server address (https://…)").plain(), key("token", "API token")],
    gadgets: &[
        rest("Find in OpenCTI", CTI_ANY, CTI_FIND, "data.stixCoreObjects.edges[].node : representative.main -> Phrase | Source=entity_type | OpenCTI ID=id | Notes=representative.secondary"),
        rest("Reports", CTI_ANY, CTI_REPORTS, "data.stixCoreObjects.edges[].node.reports.edges[].node : name -> Incident | Date=published | Notes=description"),
        rest("Notes and opinions", CTI_ANY, CTI_REPORTS, "data.stixCoreObjects.edges[].node.notes.edges[].node : attribute_abstract -> Phrase | Source='OpenCTI note' | Notes=content ; data.stixCoreObjects.edges[].node.opinions.edges[].node : opinion -> Phrase | Source='OpenCTI opinion' | Notes=explanation"),
        rest("Threat actors and campaigns", CTI_ANY, CTI_LINKS, "data.stixCoreObjects.edges[].node.stixCoreRelationships.edges[].node[][entity_type=Intrusion-Set].representative.main -> Alias ; data.stixCoreObjects.edges[].node.stixCoreRelationships.edges[].node[][entity_type=Threat-Actor-Group].representative.main -> Alias ; data.stixCoreObjects.edges[].node.stixCoreRelationships.edges[].node[][entity_type=Campaign].representative.main -> Incident ; data.stixCoreObjects.edges[].node.stixCoreRelationships.edges[].node[][entity_type=Incident].representative.main -> Incident"),
        rest("Malware and tools", CTI_ANY, CTI_LINKS, "data.stixCoreObjects.edges[].node.stixCoreRelationships.edges[].node[][entity_type=Malware].representative.main -> Malware ; data.stixCoreObjects.edges[].node.stixCoreRelationships.edges[].node[][entity_type=Tool].representative.main -> Software"),
        rest("Techniques and vulnerabilities", CTI_ANY, CTI_LINKS, "data.stixCoreObjects.edges[].node.stixCoreRelationships.edges[].node[][entity_type=Attack-Pattern].representative.main -> AttackPattern ; data.stixCoreObjects.edges[].node.stixCoreRelationships.edges[].node[][entity_type=Vulnerability].representative.main -> CVE"),
        rest("Victims, sectors and places", CTI_ANY, CTI_LINKS, "data.stixCoreObjects.edges[].node.stixCoreRelationships.edges[].node[][entity_type=Organization].representative.main -> Organization ; data.stixCoreObjects.edges[].node.stixCoreRelationships.edges[].node[][entity_type=Individual].representative.main -> Person ; data.stixCoreObjects.edges[].node.stixCoreRelationships.edges[].node[][entity_type=Sector].representative.main -> Industry ; data.stixCoreObjects.edges[].node.stixCoreRelationships.edges[].node[][entity_type=Country].representative.main -> Country"),
        rest("Indicators and observables", CTI_ANY, CTI_LINKS, "data.stixCoreObjects.edges[].node.stixCoreRelationships.edges[].node[][entity_type=IPv4-Addr].representative.main -> IPv4Address ; data.stixCoreObjects.edges[].node.stixCoreRelationships.edges[].node[][entity_type=Domain-Name].representative.main -> Domain ; data.stixCoreObjects.edges[].node.stixCoreRelationships.edges[].node[][entity_type=Url].representative.main -> URL ; data.stixCoreObjects.edges[].node.stixCoreRelationships.edges[].node[][entity_type=StixFile].representative.main -> Hash ; data.stixCoreObjects.edges[].node.stixCoreRelationships.edges[].node[][entity_type=Email-Addr].representative.main -> EmailAddress ; data.stixCoreObjects.edges[].node.stixCoreRelationships.edges[].node[][entity_type=Indicator].representative.main -> Phrase ; data.stixCoreObjects.edges[].node.stixCoreRelationships.edges[].node[][entity_type=Infrastructure].representative.main -> MalwareInfrastructure"),
    ],
    ..Provider::NEW
};

const ET_SAMPLES: &str = "response[] : source -> Hash | Algorithm='MD5' | Source='ET Intelligence' | Notes='Seen {first_seen} to {last_seen}'";
const ET_EVENTS: &str = "response[] : signature -> MalwareSignature | Signature ID=sid | Date=date | Notes='Seen {count} times'";
const ET_GEO: &str = "response[] : city -> City | Country=country | Region=region | Latitude=latitude | Longitude=longitude ; response[] : country -> Country | Country Code=country_code";
const ET_SCORE: &str = "response[] : category -> Tag | Score=score | Source='ET Intelligence'";
const ETINTEL: Provider = Provider {
    id: "etintel",
    name: "Proofpoint ET Intelligence",
    about: "Malware samples, network signatures and the hosts they are tied to. Paid.",
    site: "https://etadmin.proofpoint.com/api-access",
    base: "https://api.emergingthreats.net/v1",
    headers: &[("Authorization", "<key:api_key>")],
    keys: &[key("api_key", "API key")],
    gadgets: &[
        rest("Reputation", "Domain DNSName", "/domains/<value|host>/reputation", ET_SCORE),
        rest("Malware samples that contacted it", "Domain DNSName", "/domains/<value|host>/samples", ET_SAMPLES),
        rest("Addresses it pointed to", "Domain DNSName", "/domains/<value|host>/ips", "response[] : ip -> IPv4Address | First Seen=first_seen | Last Seen=last_seen"),
        rest("Signatures triggered", "Domain DNSName", "/domains/<value|host>/events", ET_EVENTS),
        rest("Paths requested by malware", "Domain DNSName", "/domains/<value|host>/urls", "response[] -> Phrase | Source='Requested by malware'"),
        rest("Name servers", "Domain", "/domains/<value|host>/nameservers", "response[] : server -> NSRecord | First Seen=first_seen | Last Seen=last_seen"),
        rest("Registration", "Domain", "/domains/<value|domain>/whois", "response : registrant.name -> Organization | Notes='Registrant' ; response : registrant.email -> EmailAddress | Source='Registrant' ; response : registrar.name -> Company | Notes='Registrar' ; response : domain -> @self | Created=registrant.created | Updated=registrant.updated | Expires=registrant.expires"),
        rest("Location", "Domain DNSName", "/domains/<value|host>/geoloc", ET_GEO),
        rest("Reputation", "IPv4Address", "/ips/<value>/reputation", ET_SCORE),
        rest("Malware samples that contacted it", "IPv4Address", "/ips/<value>/samples", ET_SAMPLES),
        rest("Domains pointing to it", "IPv4Address", "/ips/<value>/domains", "response[] : domain -> DNSName | First Seen=first_seen | Last Seen=last_seen"),
        rest("Signatures triggered", "IPv4Address", "/ips/<value>/events", ET_EVENTS),
        rest("Paths requested by malware", "IPv4Address", "/ips/<value>/urls", "response[] -> Phrase | Source='Requested by malware'"),
        rest("Location", "IPv4Address", "/ips/<value>/geoloc", ET_GEO),
        rest("Network owner", "IPv4Address", "/ips/<value>/asn", "response : 'AS{asn}' -> AS | Owner=owner | Country=country ; response.owner -> Organization ; response.reverse_lookup -> DNSName"),
        rest("Sample details", "Hash", "/samples/<value|lower>", "response : md5sum -> @self | File Type=file_type | File Size=file_size | Submitted=submit_date ; response : sha256 -> Hash | Algorithm='SHA-256'"),
        rest("Addresses it contacted", "Hash", "/samples/<value|lower>/connections", "response[] : destination_ip -> IPv4Address | Notes='Port {destination_port} {protocol}' | Last Seen=date"),
        rest("Names it looked up", "Hash", "/samples/<value|lower>/dns", "response[] : domain -> DNSName | Record Type=record_type | Last Seen=date"),
        rest("Pages it requested", "Hash", "/samples/<value|lower>/http", "response[] : 'http://{domain}{url}' -> URL | Notes='{method} {date}' ; response[].domain -> DNSName ; response[].user_agent -> Phrase | Source='User agent'"),
        rest("Signatures triggered", "Hash", "/samples/<value|lower>/events", "response[] : signature_name -> MalwareSignature | Signature ID=sid | Date=date"),
        rest("Addresses that triggered it", "MalwareSignature", "/sids/<prop:Signature ID>/ips", "response[] : ip -> IPv4Address | First Seen=first_seen | Last Seen=last_seen").ask(&["Signature ID"]),
        rest("Domains that triggered it", "MalwareSignature", "/sids/<prop:Signature ID>/domains", "response[] : domain -> DNSName | First Seen=first_seen | Last Seen=last_seen").ask(&["Signature ID"]),
        rest("Malware samples that triggered it", "MalwareSignature", "/sids/<prop:Signature ID>/samples", ET_SAMPLES).ask(&["Signature ID"]),
        rest("Signature details", "MalwareSignature", "/sids/<prop:Signature ID>/summary", "response.metadata : name -> @self | Category=category | Severity=severity | Class=classtype | About=description ; response.metadata.mitre_tags[] -> AttackPattern").ask(&["Signature ID"]),
        rest("References", "MalwareSignature", "/sids/<prop:Signature ID>/references", "response[].reference_urls[] -> URL").ask(&["Signature ID"]),
        rest("About this family", "MalwareFamily Malware", "/malware/<value>", "response : name -> @self | About=description"),
        rest("About this group", "Gang", "/actors/<value>", "response : name -> @self | About=description"),
        rest("Exploitation trend", "CVE", "/cve/<value|upper>", "response : cve -> @self | About=description | First Seen=pfpt_first_observed | Last Seen=pfpt_last_observed | Trend=seven_day_trend | Known Exploited=known_exploited_vulnerabilities | CVSS=basemetricv3.cvssData.baseScore"),
    ],
    ..Provider::NEW
};
