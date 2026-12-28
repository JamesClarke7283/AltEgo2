//! People, email addresses, phone numbers and leaked accounts.

use crate::model::*;

pub const PROVIDERS: &[&Provider] = &[&HIBP, &PWNED_PASSWORDS, &HUNTER, &CLEARBIT, &FULLCONTACT, &PDL, &OPENCNAM, &NUMVERIFY, &IPQS, &OSINTIND, &ESPY, &TWILIO, &EMAILREP, &XPOSED];

const HIBP: Provider = Provider {
    id: "hibp",
    name: "Have I Been Pwned",
    about: "Which data breaches an address appears in. Breach details need no key.",
    site: "https://haveibeenpwned.com/API/Key",
    base: "https://haveibeenpwned.com/api/v3",
    headers: &[("hibp-api-key", "<key:api_key>")],
    keys: &[key("api_key", "API key").optional()],
    gadgets: &[
        rest("Breaches", "EmailAddress", "/breachedaccount/<value>?truncateResponse=false", "[] : Title -> Incident | Date=BreachDate | Severity='{PwnCount} accounts' | Notes=DataClasses"),
        rest("Pastes", "EmailAddress", "/pasteaccount/<value>", "[] : '{Source} {Id}' -> Phrase | Source=Title | Notes='{Date}, {EmailCount} addresses'"),
        rest("Breaches of this site", "Domain", "/breaches?domain=<value|domain>", "[] : Title -> Incident | Date=BreachDate | Severity='{PwnCount} accounts' | Notes=DataClasses"),
        rest("Breached accounts at this domain", "Domain", "/breacheddomain/<value|domain>", "{} -> Alias"),
        rest("Breach details", "Incident Phrase", "/breach/<value>", ". : Title -> @self | Date=BreachDate | Accounts=PwnCount | Data=DataClasses | Verified=IsVerified ; Domain -> Domain"),
        rest("Addresses in stealer logs for this site", "Domain", "/stealerlogsbywebsitedomain/<value|domain>", "[] -> EmailAddress | Source='Stealer logs'"),
        rest("Sites in stealer logs", "EmailAddress", "/stealerlogsbyemail/<value>", "[] -> Domain | Notes='Stealer logs'"),
    ],
    ..Provider::NEW
};

const PWNED_PASSWORDS: Provider = Provider {
    id: "pwnedpasswords",
    name: "Pwned Passwords",
    about: "How often a password appears in breaches. Only five characters of its hash are sent.",
    site: "https://haveibeenpwned.com/Passwords",
    gadgets: &[native("Times seen in breaches", "PlaintextPassword HashPassword", "pwned_password")],
    ..Provider::NEW
};

const HUNTER: Provider = Provider {
    id: "hunter",
    name: "Hunter",
    about: "Professional email addresses.",
    site: "https://hunter.io/api-keys",
    base: "https://api.hunter.io/v2",
    query: "api_key=<key:api_key>",
    keys: &[key("api_key", "API key")],
    gadgets: &[
        rest("Email addresses", "Domain", "/domain-search?limit=<limit>&domain=<value|domain>", "data.emails[] : value -> EmailAddress | Source=sources[0].uri | Verified=verification.status | Notes='{first_name} {last_name} {position}'"),
        rest("People", "Domain", "/domain-search?limit=<limit>&domain=<value|domain>", "data.emails[] : '{first_name} {last_name}' -> Person | Notes='{position} {value}'"),
        rest("Email addresses at this company", "Organization", "/domain-search?limit=<limit>&company=<value>", "data.emails[] : value -> EmailAddress | Source=sources[0].uri | Notes='{first_name} {last_name} {position}' ; data.domain -> Domain"),
        rest("Email address at a domain", "Person", "/email-finder?domain=<prop:Domain>&full_name=<value>", "data : email -> EmailAddress | Verified=verification.status | Notes='Confidence {score}'").ask(&["Domain"]),
        rest("Email address at a company", "Person", "/email-finder?company=<prop:Company>&full_name=<value>", "data : email -> EmailAddress | Verified=verification.status | Notes='Confidence {score}'").ask(&["Company"]),
        rest("Verify this address", "EmailAddress", "/email-verifier?email=<value>", "data : email -> @self | Verified=status | Score=score | Disposable=disposable | Webmail=webmail | Accepts All=accept_all"),
        rest("Where this address was published", "EmailAddress", "/email-verifier?email=<value>", "data.sources[] : uri -> URL | Notes='Last seen {last_seen_on}' ; data.sources[].domain -> Domain"),
        rest("Person and company", "EmailAddress", "/combined/find?email=<value>", "data.person.name.fullName -> Person ; data.person.location -> Location ; data.company.name -> Company ; data.company.domain -> Domain ; data.person.linkedin.handle -> AffiliationLinkedIn | Username=data.person.linkedin.handle ; data.person.twitter.handle -> AffiliationTwitter | Username=data.person.twitter.handle"),
        rest("Company details", "Domain", "/companies/find?domain=<value|domain>", "data.name -> Company | Industry=data.category.industry | Country=data.geo.country | Notes=data.description ; data.phone -> PhoneNumber ; data.location -> Location ; data.site.emailAddresses -> EmailAddress"),
        rest("Other addresses at this host", "EmailAddress", "/domain-search?limit=<limit>&domain=<value|domain>", "data.emails[] : value -> EmailAddress | Notes='{first_name} {last_name} {position}'"),
    ],
    ..Provider::NEW
};

const CB_PERSON: &str = "name.fullName -> Person | Location=location | Notes='{employment.title} {bio}' ; employment : name -> Company | Domain=domain ; location -> Location ; site -> URL ; avatar -> Image ; twitter.handle -> AffiliationTwitter | Username=twitter.handle ; linkedin.handle -> AffiliationLinkedIn | Username=linkedin.handle ; github.handle -> AffiliationGitHub | Username=github.handle ; facebook.handle -> AffiliationFacebook | Username=facebook.handle";
const CB_COMPANY: &str = "name -> Company | Domain=domain | Country=geo.country | Industry=category.industry | Employees=metrics.employees | Founded=foundedYear | Notes=description ; location -> Location ; site.phoneNumbers[] -> PhoneNumber ; site.emailAddresses[] -> EmailAddress ; twitter.handle -> AffiliationTwitter | Username=twitter.handle ; facebook.handle -> AffiliationFacebook | Username=facebook.handle";
const CLEARBIT: Provider = Provider {
    id: "clearbit",
    name: "Clearbit",
    about: "Person and company enrichment. Only for keys from 2023 or earlier: Clearbit no longer issues new ones.",
    site: "https://dashboard.clearbit.com/",
    base: "https://company.clearbit.com",
    headers: &[("Authorization", "Bearer <key:api_key>")],
    keys: &[key("api_key", "API key")],
    gadgets: &[
        rest("Person", "EmailAddress", "https://person.clearbit.com/v2/people/find?email=<value>", CB_PERSON),
        rest("Company", "Domain Website DNSName", "/v2/companies/find?domain=<value|domain>", CB_COMPANY),
        rest("Other domains of this company", "Domain Website", "/v2/companies/find?domain=<value|domain>", "domainAliases[] -> Domain ; parent.domain -> Domain | Notes='Parent company' ; ultimateParent.domain -> Domain | Notes='Ultimate parent company'"),
        rest("Technologies", "Domain Website", "/v2/companies/find?domain=<value|domain>", "tech[] -> BuiltWithTechnology"),
        rest("Domain of this company", "Organization", "/v1/domains/find?name=<value>", "domain -> Domain"),
        rest("Company behind this address", "IPv4Address", "https://reveal.clearbit.com/v1/companies/find?ip=<value>", "company : name -> Company | Domain=domain | Industry=category.industry | Notes=description ; domain -> Domain"),
    ],
    ..Provider::NEW
};

const FULLCONTACT: Provider = Provider {
    id: "fullcontact",
    name: "FullContact",
    about: "Person and company enrichment.",
    site: "https://platform.fullcontact.com/",
    base: "https://api.fullcontact.com/v3",
    headers: &[("Authorization", "Bearer <key:api_key>")],
    keys: &[key("api_key", "API key")],
    gadgets: &[
        rest("Person", "EmailAddress", r#"POST /person.enrich << {"email":"<value>"}"#, PERSON_OUT),
        rest("Person", "PhoneNumber", r#"POST /person.enrich << {"phone":"<value>"}"#, PERSON_OUT),
        rest("Person", "AffiliationTwitter", r#"POST /person.enrich << {"twitter":"<prop:Username|handle>"}"#, PERSON_OUT),
        rest("Company", "Domain", r#"POST /company.enrich << {"domain":"<value|domain>"}"#, "name -> Company | Notes=bio ; location -> Location ; linkedin -> URL ; twitter -> URL ; facebook -> URL"),
    ],
    ..Provider::NEW
};
const PERSON_OUT: &str = "fullName -> Person | Notes='{title} {bio}' ; organization -> Company ; location -> Location ; twitter -> URL ; linkedin -> URL ; facebook -> URL ; details.emails[].value -> EmailAddress ; details.phones[].value -> PhoneNumber";

const PDL: Provider = Provider {
    id: "pdl",
    name: "People Data Labs",
    about: "Professional profiles.",
    site: "https://dashboard.peopledatalabs.com/api-keys",
    base: "https://api.peopledatalabs.com/v5",
    headers: &[("X-Api-Key", "<key:api_key>")],
    keys: &[key("api_key", "API key")],
    gadgets: &[
        rest("Person", "EmailAddress", "/person/enrich?email=<value>", "data : full_name -> Person | Location=location_name | Notes='{job_title} {job_company_name}'"),
        rest("Person", "PhoneNumber", "/person/enrich?phone=<value>", "data : full_name -> Person | Location=location_name | Notes='{job_title} {job_company_name}'"),
        rest("Person", "Affiliation", "/person/enrich?profile=<prop:Profile URL>", "data : full_name -> Person | Location=location_name | Notes='{job_title} {job_company_name}'"),
        rest("Social profiles", "EmailAddress", "/person/enrich?email=<value>", "data.profiles[] : username -> Affiliation | Network=network | Username=username | Profile URL='https://{url}'"),
        rest("Social profiles", "Person", "/person/enrich?name=<value>&location=<prop:Location>", "data.profiles[] : username -> Affiliation | Network=network | Username=username | Profile URL='https://{url}'").ask(&["Location"]),
        rest("Employers", "EmailAddress", "/person/enrich?email=<value>", "data.experience[] : company.name -> Company | Domain=company.website | Industry=company.industry | Notes='{title.name} {start_date} {end_date}'"),
        rest("Employers", "Person", "/person/enrich?name=<value>&location=<prop:Location>", "data.experience[] : company.name -> Company | Domain=company.website | Industry=company.industry | Notes='{title.name} {start_date} {end_date}'").ask(&["Location"]),
        rest("Contact details", "Person", "/person/enrich?name=<value>&location=<prop:Location>", "data.work_email -> EmailAddress ; data.personal_emails -> EmailAddress ; data.emails[].address -> EmailAddress ; data.mobile_phone -> PhoneNumber ; data.phone_numbers -> PhoneNumber").ask(&["Location"]),
        rest("Phone numbers", "EmailAddress", "/person/enrich?email=<value>", "data.mobile_phone -> PhoneNumber ; data.phone_numbers -> PhoneNumber"),
        rest("Other addresses", "EmailAddress", "/person/enrich?email=<value>", "data.work_email -> EmailAddress ; data.personal_emails -> EmailAddress ; data.emails[].address -> EmailAddress"),
        rest("Skills and interests", "EmailAddress", "/person/enrich?email=<value>", "data.skills -> Phrase | Notes='Skill' ; data.interests -> Phrase | Notes='Interest'"),
        rest("Education", "EmailAddress", "/person/enrich?email=<value>", "data.education[] : school.name -> EducationInstitution | Domain=school.website | Notes=degrees"),
        rest("Location", "EmailAddress", "/person/enrich?email=<value>", "data : location_name -> Location | Country=location_country"),
        rest("Company", "Domain", "/company/enrich?website=<value>", ". : display_name -> Company | Industry=industry | Country=location.country | Notes=summary ; location.name -> Location ; profiles -> URL"),
    ],
    ..Provider::NEW
};

const OPENCNAM: Provider = Provider {
    id: "opencnam",
    name: "OpenCNAM",
    about: "Caller names for US and Canadian numbers.",
    site: "https://www.opencnam.com/",
    base: "https://api.opencnam.com/v3",
    query: "format=json&account_sid=<key:sid>&auth_token=<key:token>",
    keys: &[key("sid", "Account SID").plain(), key("token", "Auth token")],
    gadgets: &[rest("Caller name", "PhoneNumber", "/phone/<value>?", "name -> Person")],
    ..Provider::NEW
};

const NUMVERIFY: Provider = Provider {
    id: "numverify",
    name: "Numverify",
    about: "Carrier, line type and country of a phone number.",
    site: "https://numverify.com/dashboard",
    base: "https://apilayer.net/api",
    query: "access_key=<key:api_key>",
    keys: &[key("api_key", "API key")],
    gadgets: &[rest("Number details", "PhoneNumber", "/validate?number=<value|digits>", ". : number -> @self | Valid=valid | Country=country_name | Carrier=carrier | Type=line_type | Location=location ; country_name -> Country | Country Code=country_code")],
    ..Provider::NEW
};

const TWILIO: Provider = Provider {
    id: "twilio",
    name: "Twilio Lookup",
    about: "Carrier, line type and caller name.",
    site: "https://console.twilio.com/",
    base: "https://lookups.twilio.com/v2",
    basic: Some(("<key:sid>", "<key:token>")),
    keys: &[key("sid", "Account SID").plain(), key("token", "Auth token")],
    gadgets: &[
        rest("Number details", "PhoneNumber", "/PhoneNumbers/<value>?Fields=line_type_intelligence", ". : phone_number -> @self | Valid=valid | Country=country_code | Carrier=line_type_intelligence.carrier_name | Type=line_type_intelligence.type"),
        rest("Caller name", "PhoneNumber", "/PhoneNumbers/<value>?Fields=caller_name", "caller_name : caller_name -> Person | Notes=caller_type"),
    ],
    ..Provider::NEW
};

const IPQS: Provider = Provider {
    id: "ipqs",
    name: "IPQualityScore",
    about: "Fraud and reputation checks for addresses, numbers, IPs and links.",
    site: "https://www.ipqualityscore.com/user/settings",
    base: "https://www.ipqualityscore.com/api/json",
    keys: &[key("api_key", "API key")],
    gadgets: &[
        rest("Fraud check", "EmailAddress", "/email/<key:api_key>/<value>", ". : sanitized_email -> @self | Verified=valid | Fraud Score=fraud_score | Deliverability=deliverability | First Seen=first_seen.human | Leaked=leaked | Disposable=disposable"),
        rest("Tags", "EmailAddress", "/email/<key:api_key>/<value>", "'Deliverability: {deliverability}' -> Tag ; 'Spam trap: {spam_trap_score}' -> Tag ; 'Domain trust: {domain_trust}' -> Tag"),
        rest("Associated names and numbers", "EmailAddress", "/email/<key:api_key>/<value>", "associated_names.names -> Person ; associated_phone_numbers.phone_numbers -> PhoneNumber"),
        rest("Fraud check", "IPv4Address IPv6Address", "/ip/<key:api_key>/<value>", ". : ISP -> @self | Fraud Score=fraud_score | Proxy=proxy | VPN=vpn | Tor=tor | Recent Abuse=recent_abuse | Bot=bot_status | Connection=connection_type"),
        rest("Owner and location", "IPv4Address IPv6Address", "/ip/<key:api_key>/<value>", "organization -> Organization ; ISP -> ISP ; 'AS{ASN}' -> AS ; host -> DNSName ; . : '{city} {region} {country_code}' -> Location | City=city | Country=country_code | Latitude=latitude | Longitude=longitude"),
        rest("Tags", "IPv4Address IPv6Address", "/ip/<key:api_key>/<value>", "'Connection: {connection_type}' -> Tag ; 'Abuse: {abuse_velocity}' -> Tag ; 'VPN: {vpn}' -> Tag ; 'Tor: {tor}' -> Tag ; 'Proxy: {proxy}' -> Tag"),
        rest("Fraud check", "PhoneNumber", "/phone/<key:api_key>/<value>", ". : formatted -> @self | Valid=valid | Active=active | Fraud Score=fraud_score | Carrier=carrier | Type=line_type | Country=country | Prepaid=prepaid | VoIP=VOIP"),
        rest("Owner and location", "PhoneNumber", "/phone/<key:api_key>/<value>", "name -> Person ; carrier -> Company ; '{city} {region} {country}' -> Location ; associated_email_addresses.emails -> EmailAddress"),
        rest("Tags", "PhoneNumber", "/phone/<key:api_key>/<value>", "'Line type: {line_type}' -> Tag ; 'Risky: {risky}' -> Tag ; 'Spammer: {spammer}' -> Tag ; 'Leaked: {leaked}' -> Tag"),
        rest("Link safety", "URL Domain", "/url/<key:api_key>/<value>", ". : domain -> @self | Unsafe=unsafe | Risk Score=risk_score | Phishing=phishing | Malware=malware | Suspicious=suspicious | Category=category | Domain Age=domain_age.human"),
    ],
    ..Provider::NEW
};

const EMAILREP: Provider = Provider {
    id: "emailrep",
    name: "EmailRep",
    about: "Reputation of an email address.",
    site: "https://emailrep.io/key",
    base: "https://emailrep.io",
    headers: &[("Key", "<key:api_key>")],
    keys: &[key("api_key", "API key")],
    gadgets: &[
        rest("Reputation", "EmailAddress", "/<value>", ". : reputation -> @self | Reputation=reputation | Suspicious=suspicious | References=references | Breached=details.data_breach | First Seen=details.first_seen | Last Seen=details.last_seen"),
        rest("Services it is registered with", "EmailAddress", "/<value>", "details.profiles -> Affiliation | Network='Registered with this address'"),
    ],
    ..Provider::NEW
};

const XPOSED: Provider = Provider {
    id: "xposedornot",
    name: "XposedOrNot",
    about: "Free breach lookups without a key.",
    site: "https://xposedornot.com/api_doc",
    base: "https://api.xposedornot.com/v1",
    gadgets: &[
        rest("Breaches", "EmailAddress", "/breach-analytics?email=<value>", "ExposedBreaches.breaches_details[] : breach -> Incident | Date=xposed_date | Severity='{xposed_records} records' | Notes=xposed_data"),
        rest("Breaches of this site", "Domain", "/breaches?domain=<value|domain>", "exposedBreaches[] : breachID -> Incident | Date=breachedDate | Severity='{exposedRecords} records' | Notes=exposedData"),
    ],
    ..Provider::NEW
};

/// One account per service that knows the person.
const OI_ACCOUNTS: &str = "[] : spec_format[].profile_url.value -> URL | Title=spec_format[0].name.value | Source=module ; \
[] : spec_format[].username.value -> Alias | Platform=module | Profile URL=spec_format[0].profile_url.value | First Seen=spec_format[0].creation_date.value | Notes=spec_format[0].bio.value ; \
[] : spec_format[].name.value -> Person | Source=module | Gender=spec_format[0].gender.value | Date of Birth=spec_format[0].birthday.value ; \
[] : spec_format[].email.value -> EmailAddress | Source=module ; [] : spec_format[].phone.value -> PhoneNumber | Source=module ; \
[] : spec_format[].location.value -> Location | Source=module ; [] : spec_format[].website.value -> URL | Source=module ; \
[] : spec_format[].picture_url.value -> Image | URL=spec_format[0].picture_url.value | Source=module";
macro_rules! person_search {
    ($kind:literal) => {
        concat!(r#"POST /v2/request << {"query":"<value>","type":""#, $kind, r#"","timeout":60}"#)
    };
}
macro_rules! record_search {
    ($kind:literal) => {
        concat!(r#"POST /v3/public/request << {"query":"<value>","input_type":""#, $kind, r#""}"#)
    };
}
const OSINTIND: Provider = Provider {
    id: "osintindustries",
    name: "OSINT Industries",
    about: "Checks hundreds of sites for accounts behind an address, number, name or wallet. Uses credits; a search can take two minutes.",
    site: "https://app.osint.industries/user/api-keys",
    base: "https://api.osint.industries",
    headers: &[("api-key", "<key:api_key>")],
    keys: &[key("api_key", "API key")],
    slow: true,
    gadgets: &[
        rest("Accounts using this address", "EmailAddress", person_search!("email"), OI_ACCOUNTS),
        rest("Accounts using this number", "PhoneNumber", person_search!("phone"), OI_ACCOUNTS),
        rest("Accounts with this user name", "Alias", person_search!("username"), OI_ACCOUNTS),
        rest("Accounts with this name", "Person", person_search!("name"), OI_ACCOUNTS),
        rest("What is known about this address", "IPv4Address IPv6Address", record_search!("ip"), "modules[].results[kind=ip_search_result] : asn.asn -> AS | Owner=asn.name ; modules[].results[kind=ip_search_result] : company.name -> Organization ; modules[].results[kind=ip_search_result].hostnames[] -> DNSName ; modules[].results[kind=file_hash] : sha256 -> Hash | Algorithm='SHA-256' | Notes='{name} {analysis.threat_label}' ; modules[].results[kind=url] : url -> URL | Title=title ; modules[].results[kind=ip_abuse_report] : comment -> Phrase | Source='Abuse report' | Date=reported_at"),
        rest("What is known about this domain", "Domain", record_search!("domain"), "modules[].results[kind=domain].dns_records[type=A].value -> IPv4Address ; modules[].results[kind=domain].name_servers[] -> NSRecord ; modules[].results[kind=domain] : registrar -> Organization | Notes='Registrar' ; modules[].results[kind=host_service] : ip_str -> IPv4Address | Owner=org | ASN=asn | Country=location.country | Notes='Port {port}' ; modules[].results[kind=host_service].hostnames[] -> DNSName ; modules[].results[kind=file_hash] : sha256 -> Hash | Algorithm='SHA-256' | Notes='{name} {analysis.threat_label}' ; modules[].results[kind=threat_pulse] : name -> Event | URL=url | Start=created | Notes=description ; modules[].results[kind=threat_pulse].malware_families[] -> MalwareFamily"),
        rest("Activity of this wallet", "CryptocurrencyAddress", record_search!("wallet"), "modules[].results[kind=user] : name.value -> Alias | Platform=extra.social_platform | Profile URL=profile_url ; modules[].results[kind=onchain_transaction] : txid -> CryptocurrencyTransaction | Currency=chain | Timestamp=timestamp | Notes=method ; modules[].results[kind=onchain_nft_holding] : name -> Phrase | Source=collection | Notes='NFT on {chain}' ; modules[].results[kind=onchain_activity] : address -> @self | Time Zones=inferred_timezones | First Active=window_start | Last Active=window_end"),
        rest("Forum posts about this", "Phrase Alias Domain", record_search!("forum"), "modules[].results[kind=forum_post] : url -> URL | Title=thread.title | Notes='{author.username} {published_at}' ; modules[].results[kind=forum_thread] : url -> URL | Title=title | Notes='{author.username} {created_at}' ; modules[].results[] : author.username -> Alias | Platform='Forum' | Profile URL=author.profile_url"),
    ],
    ..Provider::NEW
};

const ESPY: Provider = Provider {
    id: "espy",
    name: "ESPY IRBIS",
    about: "People, accounts and leaked records behind a number, address or name. Paid; allows one search every 30 seconds. Leaked passwords and ID numbers are not shown.",
    site: "https://irbis.espysys.com/developer",
    base: "https://irbis.espysys.com/api",
    keys: &[key("api_key", "API key")],
    gadgets: &[
        native("Who uses this number", "PhoneNumber", "espy:combined_phone=Phone Lookup"),
        native("Web pages with this number", "PhoneNumber", "espy:combined_phone=Guess Info"),
        native("Who uses this address", "EmailAddress", "espy:combined_email=E-mail Lookup"),
        native("Web pages with this address", "EmailAddress", "espy:combined_email=Guess Info"),
        native("Profiles with this name", "Person", "espy:combined_name=Name Lookup"),
        native("Web pages with this name", "Person", "espy:combined_name=Telescope"),
        native("Leaked records with this address", "EmailAddress", "espy:deepweb==email"),
        native("Leaked records with this number", "PhoneNumber", "espy:deepweb==phone"),
        native("Leaked records with this name", "Person", "espy:deepweb==fullname"),
        native("Address location", "IPv4Address", "espy:ip_geo"),
    ],
    ..Provider::NEW
};
