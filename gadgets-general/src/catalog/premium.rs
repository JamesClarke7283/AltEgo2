//! Commercial intelligence services that sell API access to organizations.
//! Several of them hold stolen passwords; those fields are never read.

use crate::model::*;

pub const PROVIDERS: &[&Provider] = &[
    &PIPL, &SOCIALLINKS, &SHADOWDRAGON, &SPYCLOUD, &DARKOWL, &VYSION, &FLASHPOINT, &INTEL471, &CYBERSIXGILL, &SILOBREAKER, &MANDIANT, &THREATSTREAM, &THREATCONNECT, &SOCRADAR, &HYAS,
    &ZEROFOX, &COFENSE, &DIGITALSHADOWS, &ALERTSBAR,
];

const D: &str = "Domain DNSName";
const IOC: &str = "Domain DNSName IPv4Address IPv6Address URL Hash EmailAddress";

// --------------------------------------------------------------- people

const PIPL_WHO: &str = "person : names[0].display -> Person | Date of Birth=dob.display | Location=addresses[0].display ; possible_persons[] : names[0].display -> Person | Date of Birth=dob.display | Location=addresses[0].display | Notes='One of several candidates'";
const PIPL_CONTACT: &str = "person.emails[].address -> EmailAddress | Source='Pipl' ; person.phones[].display_international -> PhoneNumber ; person.addresses[].display -> Location";
const PIPL_ONLINE: &str = "person.urls[] : url -> URL | Title=@domain ; person.usernames[].content -> Alias | Platform='Pipl' ; person.images[].url -> Image";
const PIPL_LIFE: &str = "person.jobs[] : organization -> Organization | Role=title | Period='{date_range.start} to {date_range.end}' ; person.educations[] : school -> EducationInstitution | Degree=degree ; person.relationships[] : names[0].display -> Person | Relation=@subtype";
const PIPL: Provider = Provider {
    id: "pipl",
    name: "Pipl",
    about: "Identity records from an e-mail address, phone number, user name or name.",
    site: "https://pipl.com/",
    base: "https://api.pipl.com",
    query: "key=<key:api_key>",
    keys: &[key("api_key", "API key")],
    gadgets: &[
        rest("Who is this?", "EmailAddress", "/search/?email=<value>", PIPL_WHO),
        rest("Contact details", "EmailAddress", "/search/?email=<value>", PIPL_CONTACT),
        rest("Online presence", "EmailAddress", "/search/?email=<value>", PIPL_ONLINE),
        rest("Work, education and relations", "EmailAddress", "/search/?email=<value>", PIPL_LIFE),
        rest("Who is this?", "PhoneNumber", "/search/?raw_phone=<value>", PIPL_WHO),
        rest("Contact details", "PhoneNumber", "/search/?raw_phone=<value>", PIPL_CONTACT),
        rest("Online presence", "PhoneNumber", "/search/?raw_phone=<value>", PIPL_ONLINE),
        rest("Work, education and relations", "PhoneNumber", "/search/?raw_phone=<value>", PIPL_LIFE),
        rest("Who is this?", "Alias", "/search/?username=<value>", PIPL_WHO),
        rest("Contact details", "Alias", "/search/?username=<value>", PIPL_CONTACT),
        rest("Online presence", "Alias", "/search/?username=<value>", PIPL_ONLINE),
        rest("People with this name", "Person", "/search/?raw_name=<value>", PIPL_WHO),
        rest("People with this name in a place", "Person", "/search/?raw_name=<value>&raw_address=<prop:Place>", PIPL_WHO).ask(&["Place"]),
        rest("Contact details", "Person", "/search/?raw_name=<value>", PIPL_CONTACT),
        rest("Online presence", "Person", "/search/?raw_name=<value>", PIPL_ONLINE),
        rest("Work, education and relations", "Person", "/search/?raw_name=<value>", PIPL_LIFE),
    ],
    ..Provider::NEW
};

/// Only the lookups in the vendor's public guide; customers get the full list.
const SL_PROFILES: &str = "result[] : url -> Affiliation | Name='{name} {title}' | Network=url ~domain | Profile URL=url ; results[] : url -> Affiliation | Name='{name} {title}' | Network=url ~domain | Profile URL=url";
const SL_POSTS: &str = "result[] : text -> Twit | Handle=user.alias | URL='https://x.com/i/status/{id}' | Date=created ~date ; results[] : text -> Twit | Handle=user.alias | URL='https://x.com/i/status/{id}' | Date=created ~date";
const SL_USERS: &str = "result[] : alias -> AffiliationTwitter | Username=alias | Name=name | Profile URL=url | Notes=description ; results[] : alias -> AffiliationTwitter | Username=alias | Name=name | Profile URL=url | Notes=description";
const SOCIALLINKS: Provider = Provider {
    id: "sociallinks",
    name: "Social Links",
    about: "Profiles, posts and connections on social networks. Your server name comes with your API contract.",
    site: "https://sociallinks.io/products/sl-api",
    base: "https://<key:host>/api",
    headers: &[("Authorization", "<key:api_key>")],
    keys: &[key("host", "Server").plain(), key("api_key", "API key")],
    gadgets: &[
        rest("Accounts with this user name", "Alias Affiliation", "/maigret_search?query=<prop:Username>&limit=<limit>&timeout=40", "result[] : url -> Affiliation | Name=name | Username='<value>' | Network=name | Profile URL=url"),
        rest("People by name and photo", "Person", "/social_mapper/<prop:Network|lower>/v2?fullname=<value>&photo=<prop:Photo URL>&max_profiles=<limit>", SL_PROFILES).ask(&["Network", "Photo URL"]),
        rest("X profile", "AffiliationTwitter Alias", "/twitter_v2/user?query=<prop:Username>", SL_USERS),
        rest("Follows on X", "AffiliationTwitter", "/twitter_v2/user/following?query=<prop:Username>&limit=<limit>", SL_USERS),
        rest("Paid subscriptions on X", "AffiliationTwitter", "/twitter_v2/user/subscriptions?query=<prop:Username>&limit=<limit>", SL_USERS),
        rest("X posts about it", "Phrase Hashtag Person Organization Domain Alias", "/twitter_v2/search/tweets?query=<value>&limit=<limit>", SL_POSTS),
        rest("Who reposted this", "Twit", "/twitter_v2/tweet/retweeters?query=<prop:URL|tail>&limit=<limit>", SL_USERS),
    ],
    ..Provider::NEW
};

const SD_HITS: &str = "[][] : url -> Affiliation | Name=name | Network=url ~domain | Profile URL=url | Notes='{title} {text}' ; [][].avatar_url -> Image ; [][].user_ids[].email -> EmailAddress | Source='PGP key'";
const SHADOWDRAGON: Provider = Provider {
    id: "shadowdragon",
    name: "ShadowDragon SocialNet",
    about: "Accounts across many social networks.",
    site: "https://shadowdragon.io/socialnet/",
    base: "https://api.socialnet.shadowdragon.io",
    headers: &[("Authorization", "Token <key:api_key>")],
    keys: &[key("api_key", "API key")],
    gadgets: &[
        rest("Accounts", "Alias", "/search?alias=<value>&limit=<limit>", SD_HITS),
        rest("Accounts", "EmailAddress", "/search?email=<value>&limit=<limit>", SD_HITS),
        rest("Accounts", "PhoneNumber", "/search?phone=<value>&limit=<limit>", SD_HITS),
        rest("Accounts", "Person", "/search?name=<value>&limit=<limit>", SD_HITS),
        rest("Posts and accounts about it", "Phrase Hashtag Organization", "/search?phrase=<value>&limit=<limit>", SD_HITS),
    ],
    ..Provider::NEW
};

// ------------------------------------------------- breaches and dark web

const SC_WHO: &str = "results[].email -> EmailAddress | Source='SpyCloud' ; results[].username -> Alias | Platform='SpyCloud' ; results[].full_name -> Person ; results[].phone -> PhoneNumber";
const SC_WHERE: &str = "results[] : source_id -> Incident | Date=spycloud_publish_date ~date | Severity=severity | Notes='SpyCloud source {source_id}'";
const SC_HOSTS: &str = "results[].target_domain -> Domain ; results[].target_url -> URL ; results[].ip_addresses -> IPv4Address ; results[].infected_machine_id -> Device";
const SPYCLOUD: Provider = Provider {
    id: "spycloud",
    name: "SpyCloud",
    about: "Exposed accounts from breaches and infected machines. Passwords are not fetched. SpyCloud ties keys to your IP address.",
    site: "https://spycloud.com/",
    base: "https://api.spycloud.io/<key:product=enterprise-v2>",
    headers: &[("x-api-key", "<key:api_key>")],
    keys: &[key("api_key", "API key"), key("product", "Product (default enterprise-v2)").plain().optional()],
    gadgets: &[
        rest("Breach records", "EmailAddress", "/breach/data/emails/<value>", SC_WHERE),
        rest("Linked identities", "EmailAddress", "/breach/data/emails/<value>", SC_WHO),
        rest("Sites and machines involved", "EmailAddress", "/breach/data/emails/<value>", SC_HOSTS),
        rest("Breach records", "Alias", "/breach/data/usernames/<value>", SC_WHERE),
        rest("Linked identities", "Alias", "/breach/data/usernames/<value>", SC_WHO),
        rest("Exposed accounts", "Domain", "/breach/data/domains/<value|domain>", SC_WHO),
        rest("Breach records", "Domain", "/breach/data/domains/<value|domain>", SC_WHERE),
        rest("Exposed accounts", "IPv4Address", "/breach/data/ips/<value>", SC_WHO),
        rest("Exposed accounts (investigations plan)", "PhoneNumber", "https://api.spycloud.io/investigations-v2/breach/data/phone-numbers/<value|digits>", SC_WHO),
        rest("About this breach", "Incident", "/breach/catalog/<value>", "results[] : title -> @self | Title=title | Records=num_records | Date=breach_date ~date | Notes=description ; results[].site -> Domain"),
        rest("Find breaches by name", "Phrase Organization", "/breach/catalog?query=<value>", "results[] : id -> Incident | Date=breach_date ~date | Severity='{num_records} records' | Notes='{title}: {description}'"),
    ],
    ..Provider::NEW
};

const DO_PAGES: &str = "results[] : title -> Document | URL=uri | Date=crawlDate ~date | Network=network | Notes='DarkOwl document {id}'";
const DO_THINGS: &str = "results[].emails -> EmailAddress | Source='DarkOwl' ; results[].ips -> IPv4Address ; results[].cryptos -> CryptocurrencyAddress ; results[].cves -> CVE ; results[].websites -> Website";
const DO_LEAKS: &str = "results[] : leak.name -> Incident | Date=crawlDate ~date | Notes='DarkOwl leak, {network}' ; results[].leak.actors -> Alias | Platform='DarkOwl actor'";
const DARKOWL: Provider = Provider {
    id: "darkowl",
    name: "DarkOwl Vision",
    about: "Dark web pages, leaks, ransomware sites and actors. Requests are signed; the private key is never sent.",
    site: "https://www.darkowl.com/",
    base: "https://api.darkowl.com/api/v1",
    sign: Some(Sign::DarkOwl),
    keys: &[key("id", "Public key").plain(), key("secret", "Private key")],
    gadgets: &[
        rest("Dark web pages", "Phrase Alias Person Organization PhoneNumber Hash URL", "/search?q=%22<value>%22&detail=snippet", DO_PAGES),
        rest("Dark web pages", "EmailAddress", "/search?email=<value>&detail=snippet", DO_PAGES),
        rest("Dark web pages", D, "/search?websiteMention=<value>&detail=snippet", DO_PAGES),
        rest("Dark web pages", "IPv4Address", "/search?ipAddress=<value>&detail=snippet", DO_PAGES),
        rest("Dark web pages", "CryptocurrencyAddress", "/search?cryptoAddress=<value>&detail=snippet", DO_PAGES),
        rest("Dark web pages", "CVE", "/search?cve=<value>&detail=snippet", DO_PAGES),
        rest("Addresses on those pages", "Phrase Alias Person Organization EmailAddress Domain CryptocurrencyAddress", "/search?q=%22<value>%22", DO_THINGS),
        rest("Leaks it appears in", "EmailAddress", "/entity/email-address?address=<value>", DO_LEAKS),
        rest("Leaks it appears in", "Domain", "/entity/email-domain?domain=<value|domain>", DO_LEAKS),
        rest("Leaks it appears in", "IPv4Address", "/entity/ip-address?address=<value>", DO_LEAKS),
        rest("Leaks it appears in", "CryptocurrencyAddress", "/entity/crypto-address?address=<value>", DO_LEAKS),
        rest("Exposed mailboxes", "Domain", "/entity/email-domain?domain=<value|domain>", "results[].email -> EmailAddress | Source='DarkOwl'"),
        rest("Ransomware posts", "Organization", "/ransomware?org_name=<value>", "results[] : title -> Incident | Date=crawlDate ~date | Severity='Ransomware' | Notes=uri ; results[].leak.actors -> Gang"),
        rest("Ransomware posts", "Domain", "/ransomware?org_domain=<value|domain>", "results[] : title -> Incident | Date=crawlDate ~date | Severity='Ransomware' | Notes=uri ; results[].leak.actors -> Gang"),
        rest("About this leak", "Incident", "/context/leak?name=<value>", ". : name -> @self | Date=dateBreached ~date | Records=leakSizeRecords | Notes=description ; targets[].targetName -> Organization ; targets[].domains -> Domain ; contextActors -> Alias | Platform='DarkOwl actor' ; attackTypes -> TTP"),
        rest("About this actor", "Alias Gang", "/actor?name=<value>", ". : name -> @self | First Seen=dateFirstSeen ~date | Last Seen=dateLastSeen ~date | Sophistication=actorSophistication | Notes=keyPoints ; aliases -> Alias | Platform='DarkOwl actor' ; countries -> Country ; actorTypes -> Tag"),
        rest("Leaks, forums and tools of this actor", "Alias Gang", "/actor?name=<value>", "leakNames -> Incident ; forumNames -> OnlineGroup ; marketNames -> OnlineGroup ; cves -> CVE ; websites -> URL ; forumMarketUsernames -> Alias ; targets.targetName -> Organization"),
        rest("About this forum or market", "Website DNSName", "/context/site?domain=<value>", ". : name -> OnlineGroup | Members=memberCount | Notes=description ; adminUsers -> Alias | Platform='Administrator' ; moderatorUsers -> Alias | Platform='Moderator' ; keyMembers -> Alias ; siteTopics -> Tag"),
        rest("Exposure rating", "Domain", "/risk?domain=<value|domain>", ". : rating -> @self | DarkOwl Rating=rating | DarkOwl Signal=signal"),
    ],
    ..Provider::NEW
};

const VY_PAGES: &str = "data.hits[] : page.pageTitle -> Document | URL='{page.url.networkProtocol}://{page.url.domainName}{page.url.path}' | Date=page.detectionDate ~date | Network=page.url.network | Notes='Vysion document {page.id}'";
const VY_THINGS: &str = "data.hits[].email[].value -> EmailAddress | Source='Vysion' ; data.hits[].telegram[].value -> AffiliationTelegram ; data.hits[].skype[].value -> AffiliationSkype ; data.hits[].whatsapp[].value -> PhoneNumber ; data.hits[].bitcoin_address[].value -> BTCAddress ; data.hits[].ethereum_address[].value -> ETHAddress ; data.hits[].monero_address[].value -> CryptocurrencyAddress | Currency='Monero' ; data.hits[].page.url.domainName -> Website";
const VY_LEAKS: &str = "data.hits[] : decompressedFilename -> File | Path=filePath | Size=fileSize | Hash=fileHash | Date=detectionDate ~date | Notes=archiveSource";
const VY_VICTIMS: &str = "data.hits[] : companyName -> Organization | Country=country | Industry=industry | Ransomware Group=ransomwareGroup | Date=page.detectionDate ~date ; data.hits[].ransomwareGroup -> Gang ; data.hits[].companyLink -> URL";
const VY_CHAT: &str = "data.hits[] : message -> Phrase | Source='{platform}: {channelTitle}' | Date=detectionDate ~date ; data.hits[] : username -> Alias | Platform=platform ; data.hits[] : channelTitle -> OnlineGroup | Notes='{platform} {channelId}'";
const VYSION: Provider = Provider {
    id: "vysion",
    name: "Vysion",
    about: "Dark web pages, ransomware victims, chat channels and leaked files.",
    site: "https://vysion.ai/",
    base: "https://api.vysion.ai/api/v2",
    headers: &[("x-api-key", "<key:api_key>")],
    keys: &[key("api_key", "API key")],
    gadgets: &[
        rest("Dark web pages", "Phrase Alias Person Organization Domain DNSName IPv4Address", "/document/search?q=%22<value>%22&page_size=50", VY_PAGES),
        rest("Contacts and wallets on those pages", "Phrase Alias Person Organization Domain DNSName", "/document/search?q=%22<value>%22&page_size=50", VY_THINGS),
        rest("Dark web pages", "EmailAddress", "/document/email/<value>?page_size=50", VY_PAGES),
        rest("Contacts and wallets on those pages", "EmailAddress", "/document/email/<value>?page_size=50", VY_THINGS),
        rest("Ransomware victims", "Organization Domain Phrase", "/victim/search?q=<value>&page_size=50", VY_VICTIMS),
        rest("Victims of this group", "Gang", "/victim/search?group=<value>&page_size=50", VY_VICTIMS),
        rest("Telegram messages", "Phrase Alias Organization Domain EmailAddress PhoneNumber", "/im/search?platform=telegram&q=<value>", VY_CHAT),
        rest("Discord messages", "Phrase Alias Organization Domain EmailAddress", "/im/search?platform=discord&q=<value>", VY_CHAT),
        rest("Telegram profiles", "Alias Person", "/im/search/profiles?platform=telegram&q=<value>", "data.hits[] : usernames -> AffiliationTelegram | Name='{firstName} {lastName}' | Last Seen=detectionDate ~date | Notes='Telegram user {userId}'"),
        rest("Telegram channels", "Phrase Organization OnlineGroup", "/im/search/channels?platform=telegram&q=<value>", "data.hits[] : channelTitles -> OnlineGroup | Created=creationDate ~date | Notes='Telegram channel {channelId}'"),
        rest("Leaked files", "EmailAddress", "/leak/email/<value>", VY_LEAKS),
        rest("Leaked files", "Alias", "/leak/username/<value>", VY_LEAKS),
        rest("Leaked files", "IPv4Address", "/leak/ip/<value>", VY_LEAKS),
        rest("Leaked files", "Hash", "/leak/hash/<value>", VY_LEAKS),
    ],
    ..Provider::NEW
};

const FP_SEEN: &str = "items[] : value -> @self | Flashpoint Score=score.value | Last Seen=last_seen_at ~date | Sightings=total_sightings | Report=platform_urls.ignite";
const FP_REL: &str = "items[].sightings[].related_iocs[type=domain].value -> Domain ; items[].sightings[].related_iocs[type=ipv4].value -> IPv4Address ; items[].sightings[].related_iocs[type=url].value -> URL ; items[].sightings[].related_iocs[type=sha256].value -> Hash ; items[].sightings[].related_iocs[type=md5].value -> Hash ; items[].hashes.sha256 -> Hash | Algorithm='SHA-256' ; items[].mitre_attack_ids[].name -> TTP ; items[].sightings[].tags -> Tag";
const FP_POSTS: &str = "items[] : title -> Document | Date=date ~date | Source=site_title | Notes=message ; items[] : site_actor_handle -> Alias | Platform=site_title ; items[].site_title -> OnlineGroup";
const FLASHPOINT: Provider = Provider {
    id: "flashpoint",
    name: "Flashpoint Ignite",
    about: "Forum and chat posts, finished reports, indicators and exposed accounts.",
    site: "https://app.flashpoint.io/tokens",
    base: "https://api.flashpoint.io",
    headers: &[("Authorization", "Bearer <key:token>")],
    keys: &[key("token", "API token")],
    gadgets: &[
        rest("Indicator sightings", D, "/technical-intelligence/v2/indicators?ioc_types=domain&ioc_value=%22<value>%22&embed=all", FP_SEEN),
        rest("Related indicators", D, "/technical-intelligence/v2/indicators?ioc_types=domain&ioc_value=%22<value>%22&embed=all", FP_REL),
        rest("Indicator sightings", "IPv4Address", "/technical-intelligence/v2/indicators?ioc_types=ipv4&ioc_value=%22<value>%22&embed=all", FP_SEEN),
        rest("Related indicators", "IPv4Address", "/technical-intelligence/v2/indicators?ioc_types=ipv4&ioc_value=%22<value>%22&embed=all", FP_REL),
        rest("Indicator sightings", "IPv6Address", "/technical-intelligence/v2/indicators?ioc_types=ipv6&ioc_value=%22<value>%22&embed=all", FP_SEEN),
        rest("Indicator sightings", "URL", "/technical-intelligence/v2/indicators?ioc_types=url&ioc_value=%22<value>%22&embed=all", FP_SEEN),
        rest("Related indicators", "URL", "/technical-intelligence/v2/indicators?ioc_types=url&ioc_value=%22<value>%22&embed=all", FP_REL),
        rest("Indicator sightings", "Hash", "/technical-intelligence/v2/indicators?ioc_types=<value|hashtype>&ioc_value=%22<value>%22&embed=all", FP_SEEN),
        rest("Related indicators", "Hash", "/technical-intelligence/v2/indicators?ioc_types=<value|hashtype>&ioc_value=%22<value>%22&embed=all", FP_REL),
        rest("Finished reports", "Phrase Alias Person Organization Country Industry Domain", "/finished-intelligence/v1/reports?query=<value>&limit=<limit>", "data[] : title -> Document | URL=platform_url | Date=posted_at ~date | Notes=summary ; data[].actors -> Alias | Platform='Flashpoint actor' ; data[].tags -> Tag"),
        rest("Forum and chat posts", "Phrase Alias Person Organization Domain DNSName IPv4Address URL Hash EmailAddress PhoneNumber CryptocurrencyAddress", r#"POST /sources/v2/communities << {"query":"\"<value>\"","size":50}"#, FP_POSTS),
        rest("Exposed accounts", "EmailAddress", "/sources/v1/noncommunities/search?limit=<limit>&query=%2Bbasetypes%3A(credential-sighting)%20%2Bemail%3A%22<value>%22", "hits.hits[]._source : breach.title -> Incident | Date=breach.created_at.date-time ~date | Notes='Account exposed at {domain}'"),
        rest("Exposed accounts", "Domain", "/sources/v1/noncommunities/search?limit=<limit>&query=%2Bbasetypes%3A(credential-sighting)%20%2Bdomain%3A<value|domain>", "hits.hits[]._source.email -> EmailAddress | Source='Flashpoint' ; hits.hits[]._source.breach.title -> Incident"),
    ],
    ..Provider::NEW
};

const I4_ACTORS: &str = "actors[] : handles -> Alias | Platform='{forum.title}' | First Seen=activity.first_seen_ts ~date | Last Seen=activity.last_seen_ts ~date ; actors[].forum.title -> OnlineGroup";
const I4_REPORTS: &str = "reports[] : title -> Document | URL=links.verity_portal.href | Date=released_ts ~date | Source='Intel 471' | Notes=executive_summary";
const I4_ENT: &str = "reports[].actor_subject_of_report[].handle -> Alias | Platform='Intel 471' ; reports[].entities[type=Handle].value -> Alias ; reports[].entities[type=EmailAddress].value -> EmailAddress ; reports[].entities[type=ActorDomain].value -> Domain ; reports[].entities[type=URL].value -> URL ; reports[].entities[type=IPAddress].value -> IPv4Address ; reports[].entities[type=MalwareFamily].value -> MalwareFamily ; reports[].entities[type=CveID].value -> CVE ; reports[].victims[].name -> Organization ; reports[].locations[].country -> Country";
const I4_CREDS: &str = "credentials[].data : credential_login -> Alias | Platform=accessed_domain ; credentials[].data.credential_sets[].name -> Incident ; credentials[].data.info_stealer.malware_family -> MalwareFamily ; credentials[].data.info_stealer.ip -> IPv4Address";
const INTEL471: Provider = Provider {
    id: "intel471",
    name: "Intel 471 Verity",
    about: "Underground actors, reports, exposed accounts and malware indicators. Uses the current Verity API, not the older Titan one.",
    site: "https://intel471.com/",
    base: "https://api.intel471.cloud/integrations",
    basic: Some(("<key:client_id>", "<key:client_secret>")),
    keys: &[key("client_id", "Client ID").plain(), key("client_secret", "Client secret")],
    gadgets: &[
        rest("Find this actor", "Alias Person", "/actors/v1/actors/stream?size=100&actor=<value>", I4_ACTORS),
        rest("Actors on this forum", "OnlineGroup", "/actors/v1/actors/stream?size=100&forum=<value>", I4_ACTORS),
        rest("Actors linked to it", "EmailAddress PhoneNumber Domain IPv4Address URL CryptocurrencyAddress Phrase", "/entities/v1/entities/stream?size=100&entity=<value>", "entities[] : actor.handles -> Alias | Platform='{actor.forum.title}' | Last Seen=activity.last_seen_ts ~date"),
        rest("Matching entities", "Phrase EmailAddress Domain", "/entities/v1/entities/stream?size=100&entity=<value>", "entities[type=EmailAddress].value -> EmailAddress ; entities[type=Handle].value -> Alias ; entities[type=ActorDomain].value -> Domain ; entities[type=IPAddress].value -> IPv4Address ; entities[type=URL].value -> URL ; entities[type=Phone].value -> PhoneNumber ; entities[type=MalwareFamily].value -> MalwareFamily"),
        rest("Observed activity", "Domain IPv4Address URL Hash EmailAddress", "/observables/v1/observables/stream?size=100&observable=<value>", "observables[] : value -> @self | First Seen=activity.first_seen_ts ~date | Last Seen=activity.last_seen_ts ~date | Seen As=type | Country=geo_ip.country"),
        rest("Researcher reports", "Phrase Alias Organization Domain EmailAddress IPv4Address URL Hash", "/intel-report/v1/reports/info/stream?size=50&text_filter=<value>", I4_REPORTS),
        rest("People and things in those reports", "Phrase Alias Organization Domain EmailAddress IPv4Address", "/intel-report/v1/reports/info/stream?size=50&text_filter=<value>", I4_ENT),
        rest("Finished intelligence", "Phrase Alias Organization Country Industry", "/intel-report/v1/reports/fintel/stream?size=50&text_filter=<value>", I4_REPORTS),
        rest("Breach alerts", "Organization Domain Phrase", "/intel-report/v1/reports/breach-alert/stream?size=50&text_filter=<value>", "reports[] : title -> Incident | Date=released_ts ~date | Notes=links.verity_portal.href ; reports[].victims[].name -> Organization"),
        rest("Malware reports", "Malware MalwareFamily Phrase", "/intel-report/v1/reports/malware/stream?size=50&malware_family=<value>", I4_REPORTS),
        rest("Malware indicators", "Malware MalwareFamily", "/indicators/v1/indicators/stream?size=100&malware_family_name=<value|lower>", "indicators[].data.domain -> Domain ; indicators[].data.url -> URL ; indicators[].data.ipv4.ip_address -> IPv4Address ; indicators[].data.email -> EmailAddress ; indicators[].data.file.sha256 -> Hash | Algorithm='SHA-256' ; indicators[].kill_chain_phases[].phase_name -> TTP"),
        rest("Malware behind it", "Domain DNSName IPv4Address URL Hash", "/indicators/v1/indicators/stream?size=100&text_filter=<value>", "indicators[] : threat.data.malware_family.name -> MalwareFamily | First Seen=activity.first_seen_ts ~date | Notes=description"),
        rest("Vulnerability report", "CVE", "/intel-report/v1/reports/vulnerability/stream?size=20&cve_name=<value|upper>", "reports[] : name -> @self | Severity=risk_level | Affected Product='{vendor_name} {product_name}' | Exploit Status=exploit_status | Patch Status=patch_status | Report=links.verity_portal.href"),
        rest("Exposed accounts", "Domain", "/creds/v1/credentials/stream?size=100&domain=<value|domain>", I4_CREDS),
        rest("Exposed accounts", "EmailAddress", "/creds/v1/credentials/stream?size=100&credential_login=<value>", I4_CREDS),
    ],
    ..Provider::NEW
};

const SG_IOC: &str = "items[] : sixgill_posttitle -> Document | URL=postid_link | Date=created ~date | Source=sixgill_source | Notes=description ; items[] : sixgill_actor -> Alias | Platform=sixgill_source ; items[].labels -> Tag";
const CYBERSIXGILL: Provider = Provider {
    id: "cybersixgill",
    name: "Cybersixgill",
    about: "Underground posts, actors and exploit chances, now part of Bitsight.",
    site: "https://portal.cybersixgill.com/",
    base: "https://api.cybersixgill.com",
    headers: &[("X-Channel-Id", "<key:channel=altego2>")],
    oauth: Some(OAuth { token_url: "https://api.cybersixgill.com/auth/token", form: "grant_type=client_credentials&client_id=<key:client_id>&client_secret=<key:client_secret>" }),
    keys: &[key("client_id", "Client ID").plain(), key("client_secret", "Client secret"), key("channel", "Channel ID").plain().optional()],
    gadgets: &[
        rest("Underground posts", "Phrase Alias Person Organization Domain EmailAddress IPv4Address PhoneNumber CVE Malware", r#"POST /intel/intel_items << {"query":"\"<value>\"","results_size":50,"partial_content":true}"#, "intel_items[] : title -> Document | Date=date ~date | Source=site | Notes=content ; intel_items[] : creator -> Alias | Platform=site ; intel_items[].site -> OnlineGroup"),
        rest("Posts sharing this indicator", D, r#"POST /ioc/enrich << {"ioc_type":"domain","ioc_value":"<value>","skip":0}"#, SG_IOC),
        rest("Posts sharing this indicator", "IPv4Address", r#"POST /ioc/enrich << {"ioc_type":"ip","ioc_value":"<value>","skip":0}"#, SG_IOC),
        rest("Posts sharing this indicator", "URL", r#"POST /ioc/enrich << {"ioc_type":"url","ioc_value":"<value>","skip":0}"#, SG_IOC),
        rest("Posts sharing this indicator", "Hash", r#"POST /ioc/enrich << {"ioc_type":"hash","ioc_value":"<value>","skip":0}"#, SG_IOC),
        rest("Posts by this actor", "Alias", r#"POST /ioc/enrich << {"sixgill_field":"actor","sixgill_field_value":"<value>","skip":0}"#, "items[] : sixgill_posttitle -> Document | URL=postid_link | Date=created ~date | Source=sixgill_source | Notes=description ; items[].labels -> Tag"),
        rest("Exploit score", "CVE", "/dve_enrich/<value|upper>", ". : name -> @self | DVE Score=x_sixgill_info.score.current | Highest Score=x_sixgill_info.score.highest.value | Exploit Chance=x_sixgill_info.score.previouslyExploited | Severity=x_sixgill_info.nvd.v3.severity | Notes=description"),
    ],
    ..Provider::NEW
};

const SILOBREAKER: Provider = Provider {
    id: "silobreaker",
    name: "Silobreaker",
    about: "News, blogs, reports and who or what is mentioned with your subject. Requests are signed; the shared key is never sent.",
    site: "https://www.silobreaker.com/",
    base: "https://api.silobreaker.com/v2",
    sign: Some(Sign::Silobreaker),
    keys: &[key("id", "API key"), key("secret", "Shared key")],
    gadgets: &[
        rest("Documents that mention it", "*", "/documents/search?query=%22<value>%22&type=json&pagesize=<limit>", "Items[] : Description -> Document | URL=SourceUrl | Date=PublicationDate ~date | Source=Publisher | Type=Type"),
        rest("Paste sites that mention it", "*", "/documents/search?query=%22<value>%22%20AND%20doctype%3Apaste&type=json&pagesize=<limit>", "Items[] : Description -> Document | URL=SourceUrl | Date=PublicationDate ~date | Source=Publisher"),
        rest("People and organizations mentioned with it", "*", SB_SEARCH, "Items[].Extras.RelatedEntities.Items[Type=Person].Description -> Person ; Items[].Extras.RelatedEntities.Items[Type=Company].Description -> Company ; Items[].Extras.RelatedEntities.Items[Type=Organization].Description -> Organization ; Items[].Extras.RelatedEntities.Items[Type=GovernmentBody].Description -> Organization"),
        rest("Places mentioned with it", "*", SB_SEARCH, "Items[].Extras.RelatedEntities.Items[Type=Country].Description -> Country ; Items[].Extras.RelatedEntities.Items[Type=City].Description -> City"),
        rest("Threats mentioned with it", "*", SB_SEARCH, "Items[].Extras.RelatedEntities.Items[Type=ThreatActor].Description -> Gang ; Items[].Extras.RelatedEntities.Items[Type=Malware].Description -> Malware ; Items[].Extras.RelatedEntities.Items[Type=MitreTechnique].Description -> TTP ; Items[].Extras.RelatedEntities.Items[Type=Vulnerability].Description -> CVE"),
        rest("Indicators mentioned with it", "*", SB_SEARCH, "Items[].Extras.RelatedEntities.Items[Type=Domain].Description -> Domain ; Items[].Extras.RelatedEntities.Items[Type=Subdomain].Description -> DNSName ; Items[].Extras.RelatedEntities.Items[Type=IPv4].Description -> IPv4Address ; Items[].Extras.RelatedEntities.Items[Type=Email].Description -> EmailAddress ; Items[].Extras.RelatedEntities.Items[Type=Hash].Description -> Hash"),
    ],
    ..Provider::NEW
};
const SB_SEARCH: &str = "/documents/search?query=%22<value>%22&type=json&pagesize=50&includeEntities=True&maxNoEntities=200&extras=documentXml";

// --------------------------------------------------- threat intelligence

const MA_IND: &str = r#"POST /v4/indicator << {"requests":[{"values":["<value>"]}],"include_campaigns":true,"include_reports":true}"#;
const MANDIANT: Provider = Provider {
    id: "mandiant",
    name: "Mandiant Advantage",
    about: "Actors, malware, campaigns and indicators. Google is moving customers to Google Threat Intelligence; those keys go under VirusTotal.",
    site: "https://advantage.mandiant.com/settings",
    base: "https://api.intelligence.mandiant.com",
    headers: &[("Accept", "application/json"), ("X-App-Name", "altego2")],
    basic: Some(("<key:key_id>", "<key:secret>")),
    oauth: Some(OAuth { token_url: "https://api.intelligence.mandiant.com/token", form: "grant_type=client_credentials" }),
    keys: &[key("key_id", "Key ID").plain(), key("secret", "Key secret")],
    gadgets: &[
        rest("Threat score", IOC, MA_IND, "indicators[] : value -> @self | Mandiant Score=mscore | First Seen=first_seen ~date | Last Seen=last_seen ~date"),
        rest("Actors, malware and campaigns", IOC, MA_IND, "indicators[].attributed_associations[type=threat-actor].name -> Gang ; indicators[].attributed_associations[type=malware].name -> Malware ; indicators[].campaigns[] : name -> Incident | Notes=title ; indicators[].reports[] : title -> Document | Date=published_date ~date"),
        rest("About this actor", "Gang Alias", "/v4/actor/<value>", ". : name -> @self | Last Activity=last_activity_time ~date | Notes=description ; aliases[].name -> Alias ; industries[].name -> Industry ; locations.source[].country.name -> Country ; motivations[].name -> Tag"),
        rest("Malware, tools and flaws used", "Gang Alias", "/v4/actor/<value>", "malware[].name -> Malware ; tools[].name -> Software ; cve[].cve_id -> CVE"),
        rest("About this malware", "Malware MalwareFamily", "/v4/malware/<value>", ". : name -> @self | Last Activity=last_activity_time ~date | Notes=description ; aliases[].name -> Alias ; actors[].name -> Gang ; capabilities[].name -> TTP ; cve[].cve_id -> CVE ; industries[].name -> Industry"),
        rest("About this vulnerability", "CVE", "/v4/vulnerability/<value|upper>", ". : cve_id -> @self | Severity=risk_rating | Exploitation=exploitation_state | Notes=description ; associated_actors[].name -> Gang ; associated_malware[].name -> Malware"),
        rest("About this campaign", "Incident", "/v4/campaign/<value>", ". : name -> @self | Date=last_activity_time ~date | Notes=description ; actors[].name -> Gang ; malware[].name -> Malware ; industries[].name -> Industry ; vulnerabilities[].cve_id -> CVE"),
    ],
    ..Provider::NEW
};

const TS_FIND: &str = "/api/v2/intelligence/?limit=<limit>&value=<value>";
const TS_LIST: &str = "objects[type=domain].value -> Domain ; objects[type=ip].value -> IPv4Address ; objects[type=url].value -> URL ; objects[type=email].value -> EmailAddress ; objects[type=md5].value -> Hash";
const THREATSTREAM: Provider = Provider {
    id: "threatstream",
    name: "Anomali ThreatStream",
    about: "Indicators and actors from your ThreatStream feeds.",
    site: "https://ui.threatstream.com/",
    base: "https://<key:host=api.threatstream.com>",
    headers: &[("Authorization", "apikey <key:username>:<key:api_key>")],
    keys: &[key("username", "User name").plain(), key("api_key", "API key"), key("host", "Server (default api.threatstream.com)").plain().optional()],
    gadgets: &[
        rest("Indicator details", IOC, TS_FIND, "objects[] : value -> @self | Confidence=confidence | Threat Score=threatscore | Threat Type=itype | Status=status | Source=source | ASN=asn | Country=country"),
        rest("Tags and network owner", IOC, TS_FIND, "objects[].tags[].name -> Tag ; objects[].org -> Organization ; objects[].threat_type -> Tag"),
        rest("Indicators with this tag", "Tag Malware MalwareFamily Gang", "/api/v2/intelligence/?limit=<limit>&tags.name=<value>", TS_LIST),
        rest("Indicators in this network", "AS", "/api/v2/intelligence/?limit=<limit>&asn=<value|digits>", TS_LIST),
        rest("Find this actor", "Alias Gang Phrase", "/api/v1/actor/?limit=<limit>&name__icontains=<value>", "objects[] : name -> Gang | Notes='ThreatStream actor {id}' ; objects[].aliases[].name -> Alias ; objects[].tags[].name -> Tag"),
    ],
    ..Provider::NEW
};

const TC_IND: &str = "/api/v3/indicators?resultLimit=<limit>&fields=associatedGroups&fields=associatedIndicators&fields=tags&tql=summary%3D%22<value>%22";
const THREATCONNECT: Provider = Provider {
    id: "threatconnect",
    name: "ThreatConnect",
    about: "Indicators and groups in your own ThreatConnect. Requests are signed; the secret key is never sent.",
    site: "https://threatconnect.com/",
    base: "https://<key:host>",
    sign: Some(Sign::ThreatConnect),
    keys: &[key("host", "Server, like app.threatconnect.com").plain(), key("id", "Access ID").plain(), key("secret", "Secret key")],
    gadgets: &[
        rest("Indicator details", IOC, TC_IND, "data[] : summary -> @self | Rating=rating | Confidence=confidence | Added=dateAdded ~date | Owner=ownerName | Record=webLink"),
        rest("Groups and tags", IOC, TC_IND, "data[].associatedGroups.data[type=Adversary].name -> Alias ; data[].associatedGroups.data[type=Intrusion Set].name -> Gang ; data[].associatedGroups.data[type=Malware].name -> Malware ; data[].associatedGroups.data[type=Campaign].name -> Incident ; data[].associatedGroups.data[type=Incident].name -> Incident ; data[].associatedGroups.data[type=Report].name -> Document ; data[].associatedGroups.data[type=Vulnerability].name -> CVE ; data[].tags.data[].name -> Tag"),
        rest("Related indicators", IOC, TC_IND, "data[].associatedIndicators.data[type=Address].summary -> IPv4Address ; data[].associatedIndicators.data[type=Host].summary -> DNSName ; data[].associatedIndicators.data[type=URL].summary -> URL ; data[].associatedIndicators.data[type=File].summary -> Hash ; data[].associatedIndicators.data[type=EmailAddress].summary -> EmailAddress"),
        rest("Indicators in this group", "Alias Gang Malware Incident Document CVE", "/api/v3/groups?resultLimit=20&fields=associatedIndicators&tql=name%3D%22<value>%22", "data[].associatedIndicators.data[type=Address].summary -> IPv4Address ; data[].associatedIndicators.data[type=Host].summary -> DNSName ; data[].associatedIndicators.data[type=URL].summary -> URL ; data[].associatedIndicators.data[type=File].summary -> Hash ; data[].associatedIndicators.data[type=EmailAddress].summary -> EmailAddress"),
        rest("Find groups", "Phrase Alias Organization", "/api/v3/groups?resultLimit=<limit>&tql=summary%20contains%20%22<value>%22", "data[type=Adversary].name -> Alias ; data[type=Intrusion Set].name -> Gang ; data[type=Malware].name -> Malware ; data[type=Campaign].name -> Incident ; data[type=Incident].name -> Incident ; data[type=Report].name -> Document"),
        rest("Indicators with this tag", "Tag", "/api/v3/indicators?resultLimit=<limit>&tql=tag%3D%22<value>%22", "data[type=Address].summary -> IPv4Address ; data[type=Host].summary -> DNSName ; data[type=URL].summary -> URL ; data[type=File].summary -> Hash ; data[type=EmailAddress].summary -> EmailAddress"),
    ],
    ..Provider::NEW
};

const SR_IND: &str = r#"POST /api/ioc_enrichment/get/indicator_details << {"indicator":"<value>","fields":["indicator_details","indicator_history","indicator_relations"]}"#;
const SOCRADAR: Provider = Provider {
    id: "socradar",
    name: "SOCRadar",
    about: "Reputation and attribution of addresses, domains and files.",
    site: "https://platform.socradar.com/",
    base: "https://platform.socradar.com",
    headers: &[("Api-Key", "<key:api_key>")],
    keys: &[key("api_key", "Threat analysis API key")],
    gadgets: &[
        rest("Indicator details", "Domain DNSName IPv4Address IPv6Address URL Hash", SR_IND, "data.details : '<value>' -> @self | Signal Strength=ioc_signal_strength | Confidence=cross_source_confidence | First Seen=first_seen_date ~date | Last Seen=last_seen_date ~date | Country=country_name | ASN=asn_code ; details : '<value>' -> @self | Signal Strength=ioc_signal_strength | Confidence=cross_source_confidence | First Seen=first_seen_date ~date | Last Seen=last_seen_date ~date | Country=country_name | ASN=asn_code"),
        rest("Actors, malware and targets", "Domain DNSName IPv4Address IPv6Address URL Hash", SR_IND, "data.top_classifications.threat_actors -> Gang ; data.top_classifications.malwares -> Malware ; data.top_classifications.industries -> Industry ; top_classifications.threat_actors -> Gang ; top_classifications.malwares -> Malware ; top_classifications.industries -> Industry"),
    ],
    ..Provider::NEW
};

macro_rules! hyas {
    ($endpoint:literal, $filter:literal) => {
        concat!("POST /", $endpoint, " << {\"applied_filters\":{\"", $filter, "\":\"<value>\"}}")
    };
}
const HY_PDNS: &str = "[] : domain -> DNSName | First Seen=first_seen ~date | Last Seen=last_seen ~date ; [] : ipv4 -> IPv4Address | Owner=ip.isp.autonomous_system_organization | First Seen=first_seen ~date | Last Seen=last_seen ~date ; [] : ipv6 -> IPv6Address";
const HY_DDNS: &str = "[].domain -> DNSName ; [].a_record -> IPv4Address ; [] : created_ip -> IPv4Address | Notes='Created {domain} on {created}' ; [].email -> EmailAddress | Source='Dynamic DNS account'";
const HY_WHOIS: &str = "[] : domain -> Domain | Registrar=registrar_name | Created=domain_created_datetime ~date | Expires=domain_expires_datetime ~date ; [].email -> EmailAddress | Source='WHOIS' ; [].phone[].phone -> PhoneNumber ; [].name -> Person ; [].organization -> Organization ; [].nameserver -> NSRecord";
const HY_SAMPLE: &str = "[] : sha256 -> Hash | Algorithm='SHA-256' | Date=datetime ~date ; [] : md5 -> Hash | Algorithm='MD5' | Date=datetime ~date ; [].domain -> DNSName ; [].ipv4 -> IPv4Address";
const HY_C2: &str = "[] : actor_ipv4 -> IPv4Address | Notes='Operator address, {datetime}' ; [].c2_domain -> DNSName ; [].c2_ip -> IPv4Address ; [].c2_url -> URL ; [].email -> EmailAddress | Source='C2 registration' ; [].sha256 -> Hash";
const HY_CERT: &str = "ssl_certs[] : ssl_cert.subject_commonName -> X509Certificate | Issuer=ssl_cert.issuer_commonName | Serial Number=ssl_cert.serial_number | Valid From=ssl_cert.issue_date ~date | Valid To=ssl_cert.expire_date ~date | SHA-1=ssl_cert.sha1 ; ssl_certs[].ip -> IPv4Address";
const HY_OSI: &str = "[] : domain -> DNSName | Source=source_name ; [] : ipv4 -> IPv4Address | Source=source_name ; [] : sha256 -> Hash | Source=source_name ; [] : source_url -> URL | Title=source_name";
const HY_GEO: &str = "[] : '{latitude}, {longitude}' -> GPS | Latitude=latitude | Longitude=longitude | Date=datetime ~date | Notes=device_user_agent";
const HYAS: Provider = Provider {
    id: "hyas",
    name: "HYAS Insight",
    about: "Attacker infrastructure: passive and dynamic DNS, WHOIS, C2 and samples.",
    site: "https://insight.hyas.com/",
    base: "https://apps.hyas.com/api/ext",
    headers: &[("X-API-Key", "<key:api_key>")],
    keys: &[key("api_key", "API key")],
    gadgets: &[
        rest("Passive DNS", D, hyas!("passivedns", "domain"), HY_PDNS),
        rest("Passive DNS", "IPv4Address", hyas!("passivedns", "ipv4"), HY_PDNS),
        rest("Dynamic DNS accounts", D, hyas!("dynamicdns", "domain"), HY_DDNS),
        rest("Dynamic DNS accounts", "IPv4Address", hyas!("dynamicdns", "ip"), HY_DDNS),
        rest("Dynamic DNS accounts", "EmailAddress", hyas!("dynamicdns", "email"), HY_DDNS),
        rest("WHOIS history", "Domain", hyas!("whois", "domain"), HY_WHOIS),
        rest("Domains registered with it", "EmailAddress", hyas!("whois", "email"), HY_WHOIS),
        rest("Domains registered with it", "PhoneNumber", hyas!("whois", "phone"), HY_WHOIS),
        rest("Current WHOIS", "Domain", r#"POST https://api.hyas.com/whois/v1 << {"applied_filters":{"domain":"<value|domain>","current":true}}"#, "items[] : domain -> WHOISRecord | Registrar=registrar | Created=domain_created_datetime ~date | Expires=domain_expires_datetime ~date ; items[].email -> EmailAddress | Source='WHOIS' ; items[].organization -> Organization ; items[].nameserver -> NSRecord"),
        rest("Malware samples", D, hyas!("sample", "domain"), HY_SAMPLE),
        rest("Malware samples", "IPv4Address", hyas!("sample", "ipv4"), HY_SAMPLE),
        rest("Network use of this sample (MD5)", "Hash", hyas!("sample", "md5"), HY_SAMPLE),
        rest("Sample details", "Hash", hyas!("sample/information", "hash"), ". : '<value>' -> @self | First Seen=scan_results[0].scan_time ~date ; scan_results[] : malware_family -> MalwareFamily | Engine=av_name ; md5 -> Hash | Algorithm='MD5' ; sha256 -> Hash | Algorithm='SHA-256'"),
        rest("Command and control attribution", D, hyas!("c2attribution", "domain"), HY_C2),
        rest("Command and control attribution", "IPv4Address", hyas!("c2attribution", "ip"), HY_C2),
        rest("Command and control attribution", "EmailAddress", hyas!("c2attribution", "email"), HY_C2),
        rest("Command and control attribution (SHA-256)", "Hash", hyas!("c2attribution", "sha256"), HY_C2),
        rest("Certificates", D, hyas!("ssl_certificate", "domain"), HY_CERT),
        rest("Certificates", "IPv4Address", hyas!("ssl_certificate", "ip"), HY_CERT),
        rest("Public reporting", D, hyas!("os_indicators", "domain"), HY_OSI),
        rest("Public reporting", "IPv4Address", hyas!("os_indicators", "ipv4"), HY_OSI),
        rest("Public reporting", "Hash", r#"POST /os_indicators << {"applied_filters":{"<value|hashtype>":"<value>"}}"#, HY_OSI),
        rest("Device locations", "IPv4Address", hyas!("device_geo", "ipv4"), HY_GEO),
        rest("Device locations", "IPv6Address", hyas!("device_geo", "ipv6"), HY_GEO),
        rest("Sinkhole", "IPv4Address", hyas!("sinkhole", "ipv4"), "[] : organization_name -> Organization | Source=sink_source | Country=country_name ; [].data_port -> Port"),
    ],
    ..Provider::NEW
};

const ZF_ACCOUNTS: &str = "results[] : breach_name -> Incident | Date=created_at ~date | Notes='Account exposed: {email}' ; results[].username -> Alias | Platform='ZeroFox' ; results[].impacted_domain -> Domain";
const ZF_BOT: &str = "results[] : bot_name -> MalwareFamily | First Seen=listed_at ~date ; results[].c2_domain -> DNSName ; results[].c2_ip_address -> IPv4Address";
const ZEROFOX: Provider = Provider {
    id: "zerofox",
    name: "ZeroFox",
    about: "Phishing, botnets, exposed accounts and malware.",
    site: "https://cloud.zerofox.com/",
    base: "https://api.zerofox.com/cti",
    oauth: Some(OAuth { token_url: "https://api.zerofox.com/auth/token/", form: r#"{"username":"<key:username>","password":"<key:token>"}"# }),
    keys: &[key("username", "User name").plain(), key("token", "Password or access token")],
    gadgets: &[
        rest("Command and control", D, "/c2-domains/?domain=<value>", "results[] : domain -> @self | First Seen=created_at ~date ; results[].ip_addresses -> IPv4Address ; results[].tags -> Tag ; results[].port -> Port"),
        rest("Phishing pages", D, "/phishing/?domain=<value>", "results[] : url -> URL | Date=scanned ~date ; results[].host.ip -> IPv4Address ; results[].cert.authority -> Organization"),
        rest("Phishing pages", "IPv4Address", "/phishing/?host_ip=<value>", "results[] : url -> URL | Date=scanned ~date ; results[].domain -> Domain"),
        rest("Seen in intelligence data", "EmailAddress", "/email-addresses/?email=<value>", "results[] : email -> @self | Domain=domain | First Seen=created_at ~date"),
        rest("Exposed accounts", "EmailAddress", "/compromised-credentials/?email=<value>", ZF_ACCOUNTS),
        rest("Exposed by malware", "EmailAddress", "/botnet-compromised-credentials/?email=<value>", ZF_BOT),
        rest("Botnet activity", "IPv4Address", "/botnet/?ip=<value>", ZF_BOT),
        rest("Malware family", "Hash", "/malware/?<value|hashtype>=<value>", "results[].family -> MalwareFamily ; results[].md5 -> Hash | Algorithm='MD5' ; results[].sha256 -> Hash | Algorithm='SHA-256' ; results[].tags -> Tag ; results[].c2 -> URL"),
    ],
    ..Provider::NEW
};

const CF_THREATS: &str = "data.threats[] : label -> Incident | Date=lastPublished ~date | Severity=threatType | Notes=executiveSummary ; data.threats[].malwareFamilySet[].familyName -> MalwareFamily ; data.threats[].blockSet[].malwareFamily.familyName -> MalwareFamily ; data.threats[].campaignBrandSet[].brand.text -> Company";
const CF_IOCS: &str = "data.threats[].blockSet[] : ipDetail.ip -> IPv4Address | Owner=ipDetail.asnOrganization | Country=ipDetail.countryName | ASN=ipDetail.asn ; data.threats[].executableSet[] : md5Hex -> Hash | Algorithm='MD5' | Source=fileName ; data.threats[].domainSet[].domain -> Domain ; data.threats[].subjectSet[].subject -> Phrase | Source='Phishing subject'";
const COFENSE: Provider = Provider {
    id: "cofense",
    name: "Cofense Intelligence",
    about: "Phishing campaigns that reached inboxes, and what they delivered.",
    site: "https://www.threathq.com/",
    base: "https://www.threathq.com/apiv1",
    basic: Some(("<key:name>", "<key:token>")),
    keys: &[key("name", "Token name").plain(), key("token", "Token password")],
    gadgets: &[
        rest("Phishing campaigns", D, "POST /threat/search?threatType=all&resultsPerPage=50&domain=<value>", CF_THREATS),
        rest("Indicators in those campaigns", D, "POST /threat/search?threatType=all&resultsPerPage=50&domain=<value>", CF_IOCS),
        rest("Phishing campaigns", "IPv4Address", "POST /threat/search?threatType=all&resultsPerPage=50&ip=<value>", CF_THREATS),
        rest("Indicators in those campaigns", "IPv4Address", "POST /threat/search?threatType=all&resultsPerPage=50&ip=<value>", CF_IOCS),
        rest("Phishing campaigns", "URL", "POST /threat/search?threatType=all&resultsPerPage=50&urlSearch=<value>", CF_THREATS),
        rest("Phishing campaigns", "Hash", "POST /threat/search?threatType=all&resultsPerPage=50&allHash=<value>", CF_THREATS),
        rest("Indicators in those campaigns", "Hash", "POST /threat/search?threatType=all&resultsPerPage=50&allHash=<value>", CF_IOCS),
        rest("Phishing campaigns", "EmailAddress Phrase Organization MalwareFamily", "POST /threat/search?threatType=all&resultsPerPage=50&extractedString=<value>", CF_THREATS),
    ],
    ..Provider::NEW
};

const DS_INCIDENT: &str = "content[] : title -> Incident | Date=published ~date | Severity=severity | Type=type | DRP Incident ID=id | Notes=description";
const DS_PORTS: &str = "content[] : '{portNumber}' -> Port | Protocol=transport | IP Address=ipAddress | First Seen=discoveredOpen ~date | Notes=incident.title ; content[].ipAddress -> IPv4Address";
const DS_VULNS: &str = "content[] : cveId -> CVE | IP Address=ipAddress | First Seen=discovered ~date | Severity=incident.severity ; content[].ipAddress -> IPv4Address";
const DS_SOCKETS: &str = "content[] : domainName -> DNSName | TLS Grade=grade | TLS Issues=issues[] | IP Address=ipAddress ; content[].ipAddress -> IPv4Address ; content[].reverseDomainName -> DNSName";
const DS_BREACHES: &str = "content[] : title -> Incident | Date=occurred ~date | Severity=incident.severity | Records=recordCount | Data=dataClasses[] | URL=sourceUrl | DRP Incident ID=incident.id ; content[].domainName -> Domain | Source='Breached site'";
const DS_IOCS: &str = "content[type=IP].value -> IPv4Address | Source='Digital Shadows' ; content[type=HOST].value -> DNSName ; content[type=URL].value -> URL ; content[type=EMAIL].value -> EmailAddress ; content[type=MD5].value -> Hash | Algorithm='MD5' ; content[type=SHA1].value -> Hash | Algorithm='SHA-1' ; content[type=SHA256].value -> Hash | Algorithm='SHA-256' ; content[type=CVE].value -> CVE";
const DIGITALSHADOWS: Provider = Provider {
    id: "digitalshadows",
    name: "Digital Shadows / ReliaQuest DRP",
    about: "Leaked accounts, exposed servers and incidents concerning your organization.",
    site: "https://portal-digitalshadows.com/",
    base: "https://<key:host=portal-digitalshadows.com>/api",
    basic: Some(("<key:key>", "<key:secret>")),
    keys: &[key("key", "API key"), key("secret", "API secret"), key("host", "Server").plain().optional()],
    gadgets: &[
        rest("Leaked accounts", "Domain", r#"POST /data-breach-record/find << {"filter":{"domainNames":["<value|domain>"]},"sort":{"property":"published","direction":"DESCENDING"},"pagination":{"offset":0,"size":<limit>}}"#, "content[] : username -> EmailAddress | First Seen=published ~date | Notes='In {priorUsernameBreachCount} earlier breaches'"),
        rest("Accounts by number of breaches", "Domain", r#"POST /data-breach-usernames/find << {"filter":{"domainNames":["<value|domain>"]},"pagination":{"offset":0,"size":<limit>}}"#, "content[] : username -> EmailAddress | Breaches=breachCount"),
        rest("Breaches with accounts here", "Domain", r#"POST /data-breach/find << {"filter":{"domainNamesOnRecords":["<value|domain>"]},"sort":{"property":"occurred","direction":"DESCENDING"},"pagination":{"offset":0,"size":<limit>}}"#, DS_BREACHES),
        rest("Breaches with this account", "EmailAddress Alias", r#"POST /data-breach/find << {"filter":{"username":"<value>"},"pagination":{"offset":0,"size":<limit>}}"#, DS_BREACHES),
        rest("Incidents", "Domain DNSName", r#"POST /incidents/find << {"filter":{"domainSelection":"CUSTOM","domainName":"<value>"},"sort":{"property":"published","direction":"DESCENDING"},"pagination":{"offset":0,"size":<limit>}}"#, DS_INCIDENT),
        rest("Open ports", "Domain DNSName", r#"POST /ip-ports/find << {"filter":{"domainName":"<value>"},"pagination":{"offset":0,"size":<limit>}}"#, DS_PORTS),
        rest("Open ports", "IPv4Address", r#"POST /ip-ports/find << {"filter":{"ipAddress":"<value>"},"pagination":{"offset":0,"size":<limit>}}"#, DS_PORTS),
        rest("Vulnerabilities", "Domain DNSName", r#"POST /vulnerability/find << {"filter":{"domainName":"<value>"},"pagination":{"offset":0,"size":<limit>}}"#, DS_VULNS),
        rest("Vulnerabilities", "IPv4Address", r#"POST /vulnerability/find << {"filter":{"ipAddress":"<value>"},"pagination":{"offset":0,"size":<limit>}}"#, DS_VULNS),
        rest("Your servers with this flaw", "CVE", r#"POST /vulnerability/find << {"filter":{"cveIdentifiers":["<value|upper>"]},"pagination":{"offset":0,"size":<limit>}}"#, DS_VULNS),
        rest("TLS weaknesses", "Domain DNSName", r#"POST /secure-socket/find << {"filter":{"domain":"<value>"},"pagination":{"offset":0,"size":<limit>}}"#, DS_SOCKETS),
        rest("TLS weaknesses", "IPv4Address", r#"POST /secure-socket/find << {"filter":{"ipAddress":"<value>"},"pagination":{"offset":0,"size":<limit>}}"#, DS_SOCKETS),
        rest("Mentions in posts and reports", "Phrase Person Organization Alias Domain EmailAddress IPv4Address Hash CVE Malware Gang", r#"POST /search/find << {"query":"<value|phrase>","filter":{"types":["BLOG_POST","CHAT_MESSAGE","FORUM_POST","MARKETPLACE_LISTING","PASTE","WEB_PAGE"]},"sort":{"property":"relevance","direction":"DESCENDING"},"pagination":{"offset":0,"size":<limit>}}"#, "content[] : entity.title -> Document | Date=entity.published ~date | Author=entity.author | Type=type ; content[] : entity.author -> Alias | Platform=type"),
        rest("Intelligence reports", "Phrase Organization Domain IPv4Address Hash CVE Malware Gang", r#"POST /search/find << {"query":"<value|phrase>","filter":{"types":["INTEL_INCIDENT"]},"sort":{"property":"relevance","direction":"DESCENDING"},"pagination":{"offset":0,"size":<limit>}}"#, "content[] : entity.title -> Incident | Date=entity.published ~date | DRP Incident ID=entity.id"),
        rest("Indicators in this report", "Incident", r#"POST /intel-incidents/<prop:DRP Incident ID>/iocs << {"filter":{},"pagination":{"offset":0,"size":<limit>}}"#, DS_IOCS),
    ],
    ..Provider::NEW
};

// Alerts Bar offers these two lookups to anyone through its MCP server, which
// is plain JSON-RPC. Its REST API is documented for customers only.
const AB_COUNTS: &str = "result.structuredContent : domain -> @self | Breach Records=breaches_total | Breach Records (30 days)=breaches_month | Staff Logins From Infected Devices=stealers_staff_total | Customer Logins From Infected Devices=stealers_users_total | Staff Logins In Password Lists=heap_staff_total | Customer Logins In Password Lists=heap_users_total | Stolen Cookies=cookies_total | Exposure Last Updated=last_indexed_at";
const ALERTSBAR: Provider = Provider {
    id: "alertsbar",
    name: "Alerts Bar",
    about: "How many stolen logins and cookies are known for a domain. Counts are by the day they were found, not stolen.",
    site: "https://www.alerts.bar/",
    base: "https://mcp.alerts.bar",
    headers: &[("Accept", "application/json, text/event-stream")],
    gadgets: &[
        rest("Stolen login counts", "Domain DNSName Website", r#"POST /mcp << {"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"exposure_counts_for_domain","arguments":{"domain":"<value|domain>"}}}"#, AB_COUNTS),
        rest("Sites with stolen logins", "Domain DNSName Website", r#"POST /mcp << {"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"exposure_samples_for_domain","arguments":{"domain":"<value|domain>"}}}"#, "result.structuredContent.records[] : url ~host -> DNSName | Source='Alerts Bar random sample'"),
    ],
    ..Provider::NEW
};
