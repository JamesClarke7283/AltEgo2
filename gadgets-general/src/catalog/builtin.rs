//! Sources that need no key: AltEgo's own code and open services.

use crate::model::*;

pub const PROVIDERS: &[&Provider] = &[
    &DNS, &WHOIS, &SEARCH, &WAPPALYZER, &WEB, &TEXT, &PROPERTIES, &NETBLOCKS, &CERTS, &CRTSH, &CERTSPOTTER, &WAYBACK, &WIKIPEDIA, &PGP, &OSM,
    &TWIST, &RIPESTAT, &WATSON, &TRANSFORMS,
];

const DNS: Provider = Provider {
    id: "dns",
    name: "DNS",
    about: "Live DNS records, name guessing and zone transfers.",
    site: "https://developers.google.com/speed/public-dns/docs/doh",
    gadgets: &[
        native("IP addresses", "DNSName Domain URL", "resolve"),
        native("Host names (reverse DNS)", "IPv4Address IPv6Address", "ptr"),
        native("Mail servers (MX)", "Domain", "dns:MX"),
        native("Name servers (NS)", "Domain", "dns:NS"),
        native("Zone authority (SOA)", "Domain", "dns:SOA"),
        native("Permitted senders (SPF)", "Domain", "dns:SPF"),
        native("Mail policy (DMARC)", "Domain", "dns:DMARC"),
        native("Text records (TXT)", "Domain DNSName", "dns:TXT"),
        native("Alias target (CNAME)", "DNSName", "dns:CNAME"),
        native("Allowed certificate issuers (CAA)", "Domain", "dns:CAA"),
        native("Domain", "DNSName EmailAddress URL", "text:domain"),
        native("Parent domains", "DNSName Domain", "text:parents"),
        native("Main website", "Domain", "quick_site"),
        native("Common host names", "Domain", "brute:common"),
        native("Themed host names", "Domain", "brute:schema"),
        native("Neighbouring numbered hosts", "DNSName", "enumerate"),
        native("Websites on common ports", "DNSName", "ports").direct(),
        native("Try a zone transfer", "Domain", "axfr").direct(),
        native("Dynamic DNS names", "Alias", "dyndns"),
    ],
    ..Provider::NEW
};

const WHOIS: Provider = Provider {
    id: "whois",
    name: "WHOIS",
    about: "Registration records straight from the registries.",
    site: "https://www.iana.org/whois",
    gadgets: &[
        native("WHOIS record", "Domain IPv4Address IPv6Address", "whois:record"),
        native("Email addresses in WHOIS", "Domain IPv4Address IPv6Address", "whois:emails"),
        native("Phone numbers in WHOIS", "Domain IPv4Address IPv6Address", "whois:phones"),
        native("Registrant", "Domain IPv4Address IPv6Address", "whois:registrant"),
        native("Netblock from WHOIS", "IPv4Address IPv6Address", "whois:netblock"),
    ],
    ..Provider::NEW
};

const SEARCH: Provider = Provider {
    id: "search",
    name: "Web search",
    about: "DuckDuckGo works without a key. Add a Brave key to use Brave Search instead.",
    site: "https://api-dashboard.search.brave.com/app/keys",
    keys: &[key("brave_key", "Brave Search API key").optional()],
    gadgets: &[
        native("Websites mentioning this", "Person Alias EmailAddress PhoneNumber Phrase Organization IPv4Address Affiliation", "search:websites"),
        native("Pages mentioning this", "Person Alias EmailAddress PhoneNumber Phrase Organization IPv4Address Document Affiliation Hashtag", "search:urls"),
        native("Custom search query", "Phrase", "search:raw"),
        native("Pages on this site", "Domain DNSName", "search:site_urls"),
        native("Websites under this domain", "Domain", "search:site_websites"),
        native("Other sites mentioning this domain", "Domain", "search:mentions"),
        native("Email addresses at this domain", "Domain", "search:domain_emails"),
        native("Email addresses found with this", "Domain Person PhoneNumber Phrase EmailAddress Organization Alias", "search:emails"),
        native("Phone numbers on this domain", "Domain", "search:domain_phones"),
        native("Phone numbers found with this", "Person EmailAddress PhoneNumber Phrase Organization", "search:phones"),
        native("Documents", "Domain Phrase Person Organization", "search:documents"),
        native("Exposed files", "Domain Phrase", "search:interesting"),
        native("PDF files", "Domain Phrase Person Organization", "search:filetype=pdf"),
        native("DOC files", "Domain Phrase", "search:filetype=doc"),
        native("DOCX files", "Domain Phrase", "search:filetype=docx"),
        native("XLS files", "Domain Phrase", "search:filetype=xls"),
        native("XLSX files", "Domain Phrase", "search:filetype=xlsx"),
        native("PPT files", "Domain Phrase", "search:filetype=ppt"),
        native("CSV files", "Domain Phrase", "search:filetype=csv"),
        native("LOG files", "Domain Phrase", "search:filetype=log"),
        native("Open FTP listings", "Domain Phrase", "search:ftp"),
        native("Open web directories", "Domain Phrase", "search:http_listing"),
        native("Paste sites", "Phrase Alias EmailAddress Domain", "search:pastes"),
        native("Social profiles (all networks)", "Person Alias Organization EmailAddress", "search:social"),
        native("Facebook profiles", "Person Alias Organization", "search:social=Facebook"),
        native("Instagram profiles", "Person Alias Organization", "search:social=Instagram"),
        native("LinkedIn profiles", "Person Alias", "search:social=LinkedIn"),
        native("X / Twitter profiles", "Person Alias Organization", "search:social=Twitter"),
        native("TikTok profiles", "Person Alias Organization", "search:social=TikTok"),
        native("YouTube channels", "Person Alias Organization", "search:social=YouTube"),
        native("Telegram accounts", "Person Alias Organization", "search:social=Telegram"),
        native("Reddit accounts", "Person Alias", "search:social=Reddit"),
        native("GitHub accounts", "Person Alias Organization", "search:social=GitHub"),
        native("Snapchat accounts", "Person Alias", "search:social=Snapchat"),
        native("Pinterest profiles", "Person Alias", "search:social=Pinterest"),
        native("Quora profiles", "Person Alias", "search:social=Quora"),
        native("Twitch channels", "Person Alias", "search:social=Twitch"),
        native("VKontakte profiles", "Person Alias", "search:social=VKontakte"),
        native("OK profiles", "Person Alias", "search:social=OK"),
        native("Weibo profiles", "Person Alias", "search:social=Weibo"),
        native("Myspace profiles", "Person Alias EmailAddress", "search:social=Myspace"),
        native("Flickr profiles", "Person Alias EmailAddress", "search:social=Flickr"),
        native("Strava athletes", "Person Alias", "search:social=Strava"),
        native("Duolingo profiles", "Person Alias", "search:social=Duolingo"),
        native("Vivino profiles", "Person Alias", "search:social=Vivino"),
        native("Discord invites", "Phrase Alias Organization", "search:social=Discord"),
        native("Bebo profiles", "Person Alias", "search:social=Bebo"),
    ],
    ..Provider::NEW
};

const WAPPALYZER: Provider = Provider {
    id: "wappalyzer",
    name: "Wappalyzer",
    about: "Opens a website and recognises what it is built with, from Wappalyzer's open fingerprint list.",
    site: "https://github.com/enthec/webappanalyzer",
    gadgets: &[native("Technologies this website uses", "Website URL Domain DNSName", "wappalyzer").direct()],
    ..Provider::NEW
};

const WEB: Provider = Provider {
    id: "web",
    name: "Web page",
    about: "Opens the page or file itself and reads it.",
    site: "https://git.novora.ai/novora/AltEgo2",
    gadgets: &[
        native("Page title", "URL Website", "web:title").direct(),
        native("Email addresses on the page", "URL Website", "web:emails").direct(),
        native("Phone numbers on the page", "URL Website", "web:phones").direct(),
        native("Links on the page", "URL Website", "web:links").direct(),
        native("Websites it links to", "URL Website", "web:websites").direct(),
        native("Images on the page", "URL Website", "web:images").direct(),
        native("Tracking codes", "URL Website", "web:trackers").direct(),
        native("Crypto addresses on the page (BTC)", "URL Website", "web:btc").direct(),
        native("Crypto addresses on the page (ETH)", "URL Website", "web:eth").direct(),
        native("Hashtags on the page", "URL Website", "web:hashtags").direct(),
        native("Text matching a pattern", "URL Website", "web:regex").direct().ask(&["Pattern"]),
        native("Email addresses across the site", "Website", "mirror:emails").direct(),
        native("External links across the site", "Website", "mirror:external").direct(),
        native("Document metadata", "Document File URL", "metadata").direct(),
        native("Photo EXIF data", "Image URL", "exif").direct(),
        native("Threat data in this STIX file", "Document File URL", "stix:file").direct(),
        native("Website of this page", "URL", "text:website"),
        native("Home page URL", "Website Domain", "text:url"),
    ],
    ..Provider::NEW
};

const TEXT: Provider = Provider {
    id: "text",
    name: "Text",
    about: "Finds identifiers inside text. Nothing leaves this computer.",
    site: "https://git.novora.ai/novora/AltEgo2",
    gadgets: &[
        native("Hashtags", "Twit Phrase", "props:hashtags"),
        native("Mentioned accounts", "Twit Phrase", "props:mentions"),
        native("Links", "Twit Phrase", "props:urls"),
        native("Stock symbols", "Twit Phrase", "props:stocks"),
        native("Words", "Twit Phrase", "props:words"),
        native("Threat data in this STIX text", "Phrase", "stix:text"),
        native("Email addresses", "Phrase", "text:emails"),
        native("Phone numbers", "Phrase", "text:phones"),
        native("IPv4 addresses", "Phrase", "text:ipv4"),
        native("IPv6 addresses", "Phrase", "text:ipv6"),
        native("Domains", "Phrase", "text:domains"),
        native("Defanged URLs", "Phrase", "text:defanged"),
        native("Hashes", "Phrase", "text:hashes"),
        native("MAC addresses", "Phrase", "text:macs"),
        native("CVE numbers", "Phrase", "text:cves"),
        native("ATT&CK technique IDs", "Phrase", "text:attack"),
        native("Bitcoin addresses", "Phrase", "text:btc"),
        native("Bitcoin transactions", "Phrase", "text:btc_tx"),
        native("Ethereum addresses", "Phrase", "text:eth"),
        native("Ethereum transactions", "Phrase", "text:eth_tx"),
        native("Payment card numbers", "Phrase", "text:cards"),
        native("IBANs", "Phrase", "text:ibans"),
        native("US social security numbers", "Phrase", "text:ssns"),
        native("VIN numbers", "Phrase", "text:vins"),
        native("UUIDs", "Phrase", "text:uuids"),
        native("Text matching a pattern", "Phrase", "text:custom").ask(&["Pattern"]),
        native("User name", "EmailAddress", "text:email_user"),
        native("Person from the address", "EmailAddress Alias", "text:person"),
        native("Turn into a phrase", "Alias Person Organization EmailAddress Hashtag Location", "text:phrase"),
        native("Circular area", "GPS", "text:circle"),
    ],
    ..Provider::NEW
};

const PROPERTIES: Provider = Provider {
    id: "props",
    name: "Node properties",
    about: "Finds identifiers in everything written on the node.",
    site: "https://git.novora.ai/novora/AltEgo2",
    gadgets: &[
        native("Dates", "*", "props:dates"),
        native("Domains", "*", "props:domains"),
        native("Host names", "*", "props:dnsnames"),
        native("IP addresses", "*", "props:ips"),
        native("Email addresses", "*", "props:emails"),
        native("Phone numbers", "*", "props:phones"),
        native("URLs", "*", "props:urls"),
        native("GPS coordinates", "*", "props:gps"),
        native("Every property as a phrase", "*", "props:phrases"),
    ],
    ..Provider::NEW
};

const NETBLOCKS: Provider = Provider {
    id: "net",
    name: "Netblocks",
    about: "Address arithmetic on this computer.",
    site: "https://git.novora.ai/novora/AltEgo2",
    gadgets: &[
        native("Surrounding /24 netblock", "IPv4Address", "net:natural"),
        native("Addresses in this netblock", "Netblock", "net:addresses"),
        native("Smaller netblocks", "Netblock", "net:split"),
        native("First and last address", "Netblock", "net:bounds"),
    ],
    ..Provider::NEW
};

const CERTS: Provider = Provider {
    id: "tls",
    name: "TLS certificate",
    about: "The certificate the server presents right now.",
    site: "https://git.novora.ai/novora/AltEgo2",
    gadgets: &[
        native("Certificate", "DNSName Domain URL", "cert:certificate").direct(),
        native("Certificate chain", "DNSName Domain URL", "cert:chain").direct(),
        native("Host names on the certificate", "DNSName Domain URL", "cert:names").direct(),
        native("Certificate issuer", "DNSName Domain URL", "cert:issuer").direct(),
        native("Certificate owner", "DNSName Domain URL", "cert:organization").direct(),
        native("Certificate country", "DNSName Domain URL", "cert:country").direct(),
        native("Certificate dates", "DNSName Domain URL", "cert:dates").direct(),
        native("Certificate hash and serial", "DNSName Domain URL", "cert:hash").direct(),
    ],
    ..Provider::NEW
};

const CRTSH: Provider = Provider {
    id: "crtsh",
    name: "crt.sh",
    about: "Certificate transparency logs.",
    site: "https://crt.sh/",
    base: "https://crt.sh",
    gadgets: &[
        rest("Host names in certificates", "Domain DNSName", "/?q=%25.<value|host>&output=json", "[] : common_name -> DNSName | Notes='Certificate until {not_after}'"),
        rest(
            "Certificates",
            "Domain DNSName",
            "/?q=<value|host>&output=json",
            "[] : common_name -> X509Certificate | Issuer=issuer_name | Serial Number=serial_number | Valid From=not_before | Valid To=not_after",
        ),
        rest(
            "Certificates issued to this organization",
            "Organization",
            "/?O=<value>&output=json",
            "[] : common_name -> X509Certificate | Issuer=issuer_name | Serial Number=serial_number | Valid From=not_before | Valid To=not_after",
        ),
    ],
    ..Provider::NEW
};

const CERTSPOTTER: Provider = Provider {
    id: "certspotter",
    name: "Cert Spotter",
    about: "Certificate transparency monitoring by SSLMate. A key raises the limits.",
    site: "https://sslmate.com/account/api_credentials",
    base: "https://api.certspotter.com/v1",
    headers: &[("Authorization", "Bearer <key:api_key>")],
    keys: &[key("api_key", "API key").optional()],
    gadgets: &[
        rest(
            "Current certificates",
            "Domain DNSName",
            "/issuances?domain=<value|host>&include_subdomains=true&expand=dns_names&expand=issuer&expand=cert",
            "[] : dns_names[0] -> X509Certificate | Issuer=issuer.friendly_name | Valid From=not_before | Valid To=not_after | SHA-256=cert_sha256",
        ),
        rest("Host names in certificates", "Domain DNSName", "/issuances?domain=<value|host>&include_subdomains=true&expand=dns_names", "[].dns_names -> DNSName"),
        rest("Certificate issuers", "Domain DNSName", "/issuances?domain=<value|host>&include_subdomains=true&expand=issuer", "[].issuer.friendly_name -> Organization"),
    ],
    ..Provider::NEW
};

const WAYBACK: Provider = Provider {
    id: "wayback",
    name: "Wayback Machine",
    about: "The Internet Archive's copies of web pages.",
    site: "https://archive.org/help/wayback_api.php",
    gadgets: &[
        native("Snapshots", "URL Website Domain Document File Image", "wayback:snapshots"),
        native("Snapshots between dates", "URL Website Domain Document File Image", "wayback:between").ask(&["From", "To"]),
        native("Original of this snapshot", "URL Document File Image", "wayback:original"),
        native("Archived pages of this domain", "Domain Website", "wayback:domain"),
        native("Archived documents", "Domain Website", "wayback:files"),
        native("Host names seen in the archive", "Domain", "wayback:subdomains"),
    ],
    ..Provider::NEW
};

const WIKIPEDIA: Provider = Provider {
    id: "wikipedia",
    name: "Wikipedia",
    about: "English Wikipedia articles, editors and edits.",
    site: "https://www.mediawiki.org/wiki/API:Main_page",
    base: "https://en.wikipedia.org/w/api.php?action=query&format=json&formatversion=2",
    gadgets: &[
        rest("Articles containing this", "Phrase Person Organization Location", "&list=search&srlimit=<limit>&srsearch=<value|phrase>", "query.search[] : 'https://en.wikipedia.org/wiki/{title}' ~wiki -> URL | Title=title"),
        rest("Articles with this in the title", "Phrase Person Organization Location", "&list=search&srlimit=<limit>&srsearch=intitle:<value|phrase>", "query.search[] : 'https://en.wikipedia.org/wiki/{title}' ~wiki -> URL | Title=title"),
        rest("Articles near this point", "GPS", "&list=geosearch&gsradius=10000&gslimit=<limit>&gscoord=<value>%7C<prop:Longitude>", "query.geosearch[] : 'https://en.wikipedia.org/wiki/{title}' ~wiki -> URL | Title=title | Notes='{dist} m away'"),
        rest("Articles this account edited", "Alias IPv4Address IPv6Address", "&list=usercontribs&uclimit=<limit>&ucuser=<value>", "query.usercontribs[] : 'https://en.wikipedia.org/wiki/{title}' ~wiki -> URL | Title=title"),
        rest("Edits by this account", "Alias IPv4Address IPv6Address", "&list=usercontribs&uclimit=<limit>&ucuser=<value>", "query.usercontribs[] : 'https://en.wikipedia.org/w/index.php?diff={revid}' -> URL | Title=title | Notes='{timestamp} {comment}'"),
        rest("Edits from this network", "Netblock", "&list=usercontribs&uclimit=<limit>&uciprange=<value>", "query.usercontribs[] : 'https://en.wikipedia.org/w/index.php?diff={revid}' -> URL | Title=title | Notes='{timestamp} {user}'"),
        rest("Articles edited from this network", "Netblock", "&list=usercontribs&uclimit=<limit>&uciprange=<value>", "query.usercontribs[] : 'https://en.wikipedia.org/wiki/{title}' ~wiki -> URL | Title=title"),
        rest("Editors of this article", "URL", "&prop=revisions&rvprop=user%7Ctimestamp&rvlimit=<limit>&titles=<value|tail|raw>", "query.pages[].revisions[] : user -> Alias | Platform='Wikipedia' | First Seen=timestamp"),
        rest("Edits to this article", "URL", "&prop=revisions&rvprop=ids%7Cuser%7Ctimestamp%7Ccomment&rvlimit=<limit>&titles=<value|tail|raw>", "query.pages[].revisions[] : 'https://en.wikipedia.org/w/index.php?diff={revid}' -> URL | Title='Edit by {user}' | Notes='{timestamp} {comment}'"),
        rest("Location of this article", "URL", "&prop=coordinates&titles=<value|tail|raw>", "query.pages[].coordinates[] : lat -> GPS | Longitude=lon"),
        rest("Article summary", "Phrase Person Organization Location", "&prop=extracts&exintro=1&explaintext=1&redirects=1&titles=<value>", "query.pages[] : extract -> Phrase | Source='https://en.wikipedia.org/wiki/{title}' ~wiki"),
    ],
    ..Provider::NEW
};

const PGP: Provider = Provider {
    id: "pgp",
    name: "PGP key servers",
    about: "Names and addresses on public encryption keys.",
    site: "https://keyserver.ubuntu.com/",
    gadgets: &[
        native("Email addresses on PGP keys", "Domain EmailAddress Person", "pgp:emails"),
        native("People on PGP keys", "Domain EmailAddress Person", "pgp:people"),
    ],
    ..Provider::NEW
};

const OSM: Provider = Provider {
    id: "osm",
    name: "OpenStreetMap",
    about: "Turns coordinates into places and back, using Nominatim.",
    site: "https://nominatim.org/release-docs/latest/api/Overview/",
    base: "https://nominatim.openstreetmap.org",
    gadgets: &[
        rest("Address at this point", "GPS", "/reverse?format=jsonv2&zoom=18&lat=<value>&lon=<prop:Longitude>", ". : display_name -> Location | City='{address.city}{address.town}{address.village}' | Country=address.country | Latitude=lat | Longitude=lon"),
        rest("Region around this point", "GPS", "/reverse?format=jsonv2&zoom=8&lat=<value>&lon=<prop:Longitude>", ". : display_name -> Region | Country=address.country"),
        rest("Coordinates", "Location Organization", "/search?format=jsonv2&limit=10&q=<value>", "[] : lat -> GPS | Longitude=lon"),
        rest("Matching places", "Phrase Location", "/search?format=jsonv2&addressdetails=1&limit=20&q=<value>", "[] : display_name -> Location | City='{address.city}{address.town}' | Country=address.country | Latitude=lat | Longitude=lon"),
    ],
    ..Provider::NEW
};

const TWIST: Provider = Provider {
    id: "twist",
    name: "Lookalike domains",
    about: "Generates typing mistakes and look-alikes, and keeps those that exist.",
    site: "https://git.novora.ai/novora/AltEgo2",
    gadgets: &[native("Registered lookalikes", "Domain", "twist")],
    ..Provider::NEW
};

const RIPESTAT: Provider = Provider {
    id: "ripestat",
    name: "RIPEstat",
    about: "Routing and registration data for the whole internet, by RIPE NCC.",
    site: "https://stat.ripe.net/docs/data-api/ripestat-data-api",
    base: "https://stat.ripe.net/data",
    query: "sourceapp=altego2",
    gadgets: &[
        rest("AS announcing this", "IPv4Address IPv6Address Netblock", "/prefix-overview/data.json?resource=<value>", "data.asns[] : 'AS{asn}' -> AS | Description=holder"),
        rest("Announced netblock", "IPv4Address IPv6Address", "/network-info/data.json?resource=<value>", "data.prefix -> Netblock"),
        rest("Netblocks announced by this AS", "AS", "/announced-prefixes/data.json?resource=AS<value|digits>", "data.prefixes[].prefix -> Netblock"),
        rest("AS owner", "AS", "/as-overview/data.json?resource=AS<value|digits>", "data.holder -> Organization"),
        rest("Neighbouring networks", "AS", "/asn-neighbours/data.json?resource=AS<value|digits>", "data.neighbours[] : 'AS{asn}' -> AS | Notes=type"),
        rest("Abuse contact", "IPv4Address IPv6Address Netblock AS", "/abuse-contact-finder/data.json?resource=<value>", "data.abuse_contacts -> EmailAddress | Source='RIPEstat'"),
        rest("Networks in this country", "Country", "/country-resource-list/data.json?resource=<prop:Country Code>", "data.resources.ipv4 -> Netblock"),
        rest("Location", "IPv4Address Netblock", "/maxmind-geo-lite/data.json?resource=<value>", "data.located_resources[].locations[] : '{city} {country}' -> Location | City=city | Country=country | Latitude=latitude | Longitude=longitude"),
    ],
    ..Provider::NEW
};

const WATSON: Provider = Provider {
    id: "watson",
    name: "IBM Watson",
    about: "Natural Language Understanding: names, places and sentiment in text.",
    site: "https://cloud.ibm.com/catalog/services/natural-language-understanding",
    keys: &[key("api_key", "API key"), key("url", "Service URL").plain()],
    gadgets: &[
        native("Names and places in this text", "Twit Phrase Document URL Website", "watson:entities"),
        native("Names and places in WHOIS", "Domain IPv4Address", "watson:whois"),
        native("Sentiment", "Twit Phrase", "watson:sentiment"),
    ],
    ..Provider::NEW
};

const TRANSFORMS: Provider = Provider {
    id: "transforms",
    name: "Transform server",
    about: "Runs transforms made for Maltego on a server you or a colleague hosts. The server gets everything on the node.",
    site: "https://github.com/MaltegoTech/maltego-trx",
    slow: true,
    keys: &[key("server", "Server address (http://localhost:8080)").plain(), key("settings", "Transform settings (name=value; name=value)").optional()],
    gadgets: &[native("Run a transform by name", "*", "transform").ask(&["Transform"])],
    ..Provider::NEW
};
