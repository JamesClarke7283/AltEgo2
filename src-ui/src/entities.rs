//! The entity catalogue: every node type AltEgo knows, grouped the way
//! Maltego groups its standard and CaseFile entities.
//!
//! Type names and categories follow the public catalogue at
//! https://docs.maltego.com/en/support/solutions/articles/15000062373
//! (STIX 2 types and the abstract `Thing` / `Item` bases are left out).
//!
//! To add an entity, add one row to the `entities!` table below. Columns:
//! variant, category, slug, label, glyph, extra search words, properties.
//! The first property is what the canvas shows as the node's name.

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

use crate::components::entity_glyphs::*;

/// Palette sections.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum EntityCategory {
    Cryptocurrency,
    Devices,
    Events,
    Groups,
    Infrastructure,
    Locations,
    Malware,
    People,
    Personal,
    SocialNetwork,
    Technology,
    Tracking,
    Transportation,
    Weapons,
}

impl EntityCategory {
    /// Every category, in palette (alphabetical) order.
    pub const ALL: [EntityCategory; 14] = [
        EntityCategory::Cryptocurrency,
        EntityCategory::Devices,
        EntityCategory::Events,
        EntityCategory::Groups,
        EntityCategory::Infrastructure,
        EntityCategory::Locations,
        EntityCategory::Malware,
        EntityCategory::People,
        EntityCategory::Personal,
        EntityCategory::SocialNetwork,
        EntityCategory::Technology,
        EntityCategory::Tracking,
        EntityCategory::Transportation,
        EntityCategory::Weapons,
    ];

    pub fn label(self) -> &'static str {
        match self {
            EntityCategory::Cryptocurrency => "Cryptocurrency",
            EntityCategory::Devices => "Devices",
            EntityCategory::Events => "Events",
            EntityCategory::Groups => "Groups",
            EntityCategory::Infrastructure => "Infrastructure",
            EntityCategory::Locations => "Locations",
            EntityCategory::Malware => "Malware",
            EntityCategory::People => "People",
            EntityCategory::Personal => "Personal",
            EntityCategory::SocialNetwork => "Social Network",
            EntityCategory::Technology => "Technology",
            EntityCategory::Tracking => "Tracking",
            EntityCategory::Transportation => "Transportation",
            EntityCategory::Weapons => "Weapons",
        }
    }
}

macro_rules! entities {
    ($(
        $(#[$attr:meta])*
        $variant:ident, $category:ident, $slug:literal, $label:literal,
        $glyph:ident, $keywords:literal, [$($prop:literal),* $(,)?];
    )*) => {
        /// Saved graphs store the variant name, so renaming a variant needs a
        /// `#[serde(alias = "...")]` on its row.
        #[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
        pub enum EntityType {
            $($(#[$attr])* $variant,)*
        }

        impl EntityType {
            pub const ALL: &'static [EntityType] = &[$(EntityType::$variant),*];

            pub fn label(self) -> &'static str {
                match self { $(EntityType::$variant => $label,)* }
            }

            pub fn category(self) -> EntityCategory {
                match self { $(EntityType::$variant => EntityCategory::$category,)* }
            }

            /// Stable snake_case slug used in the drag-drop dataTransfer.
            /// Distinct from the serde representation (the variant name).
            pub fn as_str(self) -> &'static str {
                match self { $(EntityType::$variant => $slug,)* }
            }

            pub fn from_str(s: &str) -> Option<EntityType> {
                match s {
                    $($slug => Some(EntityType::$variant),)*
                    "organisation" => Some(EntityType::Organization),
                    _ => None,
                }
            }

            /// Inner SVG markup of the entity's icon.
            pub fn glyph(self) -> &'static str {
                match self { $(EntityType::$variant => $glyph,)* }
            }

            /// Extra lowercase words the palette search matches on.
            fn keywords(self) -> &'static str {
                match self { $(EntityType::$variant => $keywords,)* }
            }

            fn property_keys(self) -> &'static [&'static str] {
                match self { $(EntityType::$variant => &[$($prop),*],)* }
            }
        }
    };
}

#[rustfmt::skip]
entities! {
    // ---- Cryptocurrency ----
    BTCAddress, Cryptocurrency, "btc_address", "Bitcoin Address", BITCOIN, "btc wallet", ["Address", "Owner", "Balance", "Notes"];
    BTCBlock, Cryptocurrency, "btc_block", "Bitcoin Block", BOX, "btc", ["Block Hash", "Height", "Timestamp", "Notes"];
    BTCBlockHeight, Cryptocurrency, "btc_block_height", "Bitcoin Block Height", LAYERS, "btc", ["Height", "Timestamp", "Notes"];
    BTCTransaction, Cryptocurrency, "btc_transaction", "Bitcoin Transaction", ARROW_LEFT_RIGHT, "btc", ["Transaction Hash", "Amount", "Fee", "Timestamp", "Notes"];
    BCHAddress, Cryptocurrency, "bch_address", "Bitcoin Cash Address", BITCOIN, "bch wallet", ["Address", "Owner", "Balance", "Notes"];
    BCHBlock, Cryptocurrency, "bch_block", "Bitcoin Cash Block", BOX, "bch", ["Block Hash", "Height", "Timestamp", "Notes"];
    BCHBlockHeight, Cryptocurrency, "bch_block_height", "Bitcoin Cash Block Height", LAYERS, "bch", ["Height", "Timestamp", "Notes"];
    BCHTransaction, Cryptocurrency, "bch_transaction", "Bitcoin Cash Transaction", ARROW_LEFT_RIGHT, "bch", ["Transaction Hash", "Amount", "Fee", "Timestamp", "Notes"];
    CryptocurrencyAddress, Cryptocurrency, "cryptocurrency_address", "Cryptocurrency Address", WALLET, "crypto wallet", ["Address", "Currency", "Owner", "Balance", "Notes"];
    CryptocurrencyBlock, Cryptocurrency, "cryptocurrency_block", "Cryptocurrency Block", BOX, "crypto", ["Block Hash", "Currency", "Height", "Timestamp", "Notes"];
    CryptocurrencyBlockHeight, Cryptocurrency, "cryptocurrency_block_height", "Cryptocurrency Block Height", LAYERS, "crypto", ["Height", "Currency", "Timestamp", "Notes"];
    CryptocurrencyOwner, Cryptocurrency, "cryptocurrency_owner", "Cryptocurrency Owner", USER_KEY, "crypto holder", ["Name", "Currency", "Known Addresses", "Notes"];
    CryptocurrencyTransaction, Cryptocurrency, "cryptocurrency_transaction", "Cryptocurrency Transaction", ARROW_LEFT_RIGHT, "crypto", ["Transaction Hash", "Currency", "Amount", "Fee", "Timestamp", "Notes"];
    DogecoinAddress, Cryptocurrency, "dogecoin_address", "Dogecoin Address", COINS, "doge wallet", ["Address", "Owner", "Balance", "Notes"];
    DogecoinBlock, Cryptocurrency, "dogecoin_block", "Dogecoin Block", BOX, "doge", ["Block Hash", "Height", "Timestamp", "Notes"];
    DogecoinBlockHeight, Cryptocurrency, "dogecoin_block_height", "Dogecoin Block Height", LAYERS, "doge", ["Height", "Timestamp", "Notes"];
    DogecoinTransaction, Cryptocurrency, "dogecoin_transaction", "Dogecoin Transaction", ARROW_LEFT_RIGHT, "doge", ["Transaction Hash", "Amount", "Fee", "Timestamp", "Notes"];
    ETHAddress, Cryptocurrency, "eth_address", "Ethereum Address", COINS, "eth wallet", ["Address", "Owner", "Balance", "Notes"];
    ETHBlock, Cryptocurrency, "eth_block", "Ethereum Block", BOX, "eth", ["Block Hash", "Height", "Timestamp", "Notes"];
    ETHBlockHeight, Cryptocurrency, "eth_block_height", "Ethereum Block Height", LAYERS, "eth", ["Height", "Timestamp", "Notes"];
    ETHTransaction, Cryptocurrency, "eth_transaction", "Ethereum Transaction", ARROW_LEFT_RIGHT, "eth", ["Transaction Hash", "Amount", "Fee", "Timestamp", "Notes"];
    LTCAddress, Cryptocurrency, "ltc_address", "Litecoin Address", COINS, "ltc wallet", ["Address", "Owner", "Balance", "Notes"];
    LTCBlock, Cryptocurrency, "ltc_block", "Litecoin Block", BOX, "ltc", ["Block Hash", "Height", "Timestamp", "Notes"];
    LTCBlockHeight, Cryptocurrency, "ltc_block_height", "Litecoin Block Height", LAYERS, "ltc", ["Height", "Timestamp", "Notes"];
    LTCTransaction, Cryptocurrency, "ltc_transaction", "Litecoin Transaction", ARROW_LEFT_RIGHT, "ltc", ["Transaction Hash", "Amount", "Fee", "Timestamp", "Notes"];

    // ---- Devices ----
    Camera, Devices, "camera", "Camera", CAMERA, "cctv", ["Name", "Make", "Model", "Serial Number", "Notes"];
    Computer, Devices, "computer", "Computer", PC_CASE, "pc host", ["Name", "OS", "IP Address", "MAC Address", "Notes"];
    DesktopComputer, Devices, "desktop_computer", "Desktop Computer", COMPUTER, "pc workstation", ["Name", "OS", "IP Address", "MAC Address", "Notes"];
    Device, Devices, "device", "Device", AE_DEVICE, "", ["Name", "Type", "OS", "Notes"];
    Lens, Devices, "lens", "Lens", APERTURE, "camera", ["Name", "Make", "Model", "Serial Number", "Notes"];
    MobileComputer, Devices, "mobile_computer", "Mobile Computer", LAPTOP, "laptop notebook", ["Name", "OS", "IP Address", "MAC Address", "Notes"];
    MobilePhone, Devices, "mobile_phone", "Mobile Phone", TABLET_SMARTPHONE, "cell", ["Name", "Number", "IMEI", "Carrier", "Notes"];
    Smartphone, Devices, "smartphone", "Smartphone", SMARTPHONE, "cell iphone android", ["Name", "Number", "OS", "IMEI", "Carrier", "Notes"];

    // ---- Events ----
    Conversation, Events, "conversation", "Conversation", MESSAGES_SQUARE, "chat", ["Title", "Participants", "Date", "Summary"];
    ConversationEmail, Events, "conversation_email", "Conversation (Email)", MAIL_OPEN, "mail", ["Subject", "From", "To", "Date", "Summary"];
    ConversationPhone, Events, "conversation_phone", "Conversation (Phone)", PHONE_CALL, "call", ["Title", "Caller", "Recipient", "Date", "Duration", "Summary"];
    DateTime, Events, "datetime", "Date / Time", AE_DATE_TIME, "datetime timestamp", ["Timestamp", "Timezone", "Description"];
    Event, Events, "event", "Event", CALENDAR, "", ["Title", "Start", "End", "Location", "Notes"];
    Incident, Events, "incident", "Incident", SIREN, "crime", ["Title", "Date", "Location", "Severity", "Notes"];
    Meeting, Events, "meeting", "Meeting", HANDSHAKE, "", ["Title", "Date", "Location", "Attendees", "Notes"];
    MeetingBusiness, Events, "meeting_business", "Meeting (Business)", BRIEFCASE_BUSINESS, "", ["Title", "Date", "Location", "Attendees", "Notes"];
    MeetingSocial, Events, "meeting_social", "Meeting (Social)", PARTY_POPPER, "party", ["Title", "Date", "Location", "Attendees", "Notes"];

    // ---- Groups ----
    Company, Groups, "company", "Company", AE_COMPANY, "business corporation", ["Name", "Domain", "Country", "Industry", "Notes"];
    EducationInstitution, Groups, "education_institution", "Education Institution", GRADUATION_CAP, "school university college", ["Name", "Domain", "Country", "Type", "Notes"];
    Gang, Groups, "gang", "Gang", SKULL, "crime criminal", ["Name", "Territory", "Leader", "Activities", "Notes"];
    Industry, Groups, "industry", "Industry", FACTORY, "sector", ["Name", "Sector Code", "Notes"];
    OnlineGroup, Groups, "online_group", "Online Group", GLOBE_LOCK, "forum community", ["Name", "Platform", "URL", "Members", "Notes"];
    #[serde(alias = "Organisation")] Organization, Groups, "organization", "Organization", AE_ORGANIZATION, "organisation", ["Name", "Domain", "Country", "Industry", "Notes"];
    PoliticalMovement, Groups, "political_movement", "Political Movement", VOTE, "party", ["Name", "Country", "Ideology", "Leader", "Notes"];
    ReligiousGroup, Groups, "religious_group", "Religious Group", HAND_HEART, "religion faith", ["Name", "Religion", "Location", "Leader", "Notes"];

    // ---- Infrastructure ----
    ARecord, Infrastructure, "a_record", "A Record", TAG, "dns", ["Name", "IPv4 Address", "TTL", "Notes"];
    AAAARecord, Infrastructure, "aaaa_record", "AAAA Record", TAG, "dns", ["Name", "IPv6 Address", "TTL", "Notes"];
    AS, Infrastructure, "as", "AS", AE_AS, "asn autonomous system", ["AS Number", "Description", "Notes"];
    Banner, Infrastructure, "banner", "Banner", AE_BANNER, "", ["Banner", "Service", "Port", "Notes"];
    CPE, Infrastructure, "cpe", "CPE", PACKAGE, "platform enumeration", ["CPE Name", "Vendor", "Product", "Version", "Notes"];
    CVE, Infrastructure, "cve", "CVE", SHIELD_ALERT, "vulnerability", ["CVE ID", "Severity", "Published", "Affected Product", "Notes"];
    CWE, Infrastructure, "cwe", "CWE", BUG, "weakness", ["CWE ID", "Title", "Notes"];
    DNSName, Infrastructure, "dns_name", "DNS Name", AE_DNSNAME, "hostname", ["Name", "Record Type", "Value", "Notes"];
    Domain, Infrastructure, "domain", "Domain", AE_DOMAIN, "", ["Domain", "Registrar", "Created", "Expires", "Notes"];
    IPv4Address, Infrastructure, "ipv4_address", "IPv4 Address", AE_IPV4ADDRESS, "ip", ["Address", "Owner", "Country", "ASN", "Notes"];
    IPv6Address, Infrastructure, "ipv6_address", "IPv6 Address", WAYPOINTS, "ip", ["Address", "Owner", "Country", "ASN", "Notes"];
    ISP, Infrastructure, "isp", "ISP", TOWER_CONTROL, "internet service provider", ["Name", "Country", "ASN", "Notes"];
    MacAddress, Infrastructure, "mac_address", "MAC Address", CPU, "hardware", ["Address", "Vendor", "Notes"];
    MXRecord, Infrastructure, "mx_record", "MX Record", AE_MXRECORD, "dns mail", ["Value", "Priority", "Domain", "Notes"];
    NSRecord, Infrastructure, "ns_record", "NS Record", AE_NSRECORD, "dns nameserver", ["Value", "Domain", "Notes"];
    Netblock, Infrastructure, "netblock", "Netblock", AE_NETBLOCK, "ip range", ["CIDR", "Owner", "Country", "Notes"];
    CIDR, Infrastructure, "netblock_cidr", "Netblock CIDR", GRID_2X2, "ip range subnet", ["CIDR", "Owner", "Country", "Notes"];
    Port, Infrastructure, "port", "Port", AE_PORT, "", ["Number", "Protocol", "Service", "State"];
    Service, Infrastructure, "service", "Service", AE_SERVICE, "", ["Name", "Port", "Version", "Banner"];
    Software, Infrastructure, "software", "Software", BINARY, "application program", ["Name", "Vendor", "Version", "Notes"];
    X509Certificate, Infrastructure, "x509_certificate", "SSL Certificate", FILE_KEY, "tls x509", ["Subject", "Issuer", "Serial Number", "Valid From", "Valid To", "Notes"];
    UniqueIdentifier, Infrastructure, "unique_identifier", "Tracking Code", AE_UNIQUE_IDENTIFIER, "unique identifier analytics", ["Value", "Kind", "Source", "Notes"];
    URL, Infrastructure, "url", "URL", AE_URL, "link", ["URL", "Title", "Status Code", "Notes"];
    Website, Infrastructure, "website", "Website", AE_WEBSITE, "", ["Domain", "URL", "Technology", "Status", "Notes"];
    WebTitle, Infrastructure, "web_title", "Website Title", AE_WEB_TITLE, "web title", ["Title", "URL", "Notes"];
    WHOISRecord, Infrastructure, "whois_record", "WHOIS Record", SCROLL_TEXT, "registration", ["Domain", "Registrar", "Registrant", "Created", "Expires", "Notes"];

    // ---- Locations ----
    Airport, Locations, "airport", "Airport", PLANE, "transport", ["Name", "IATA Code", "City", "Country", "Latitude", "Longitude"];
    Church, Locations, "church", "Church", CHURCH, "worship", ["Name", "Address", "City", "Country", "Latitude", "Longitude", "Notes"];
    CircularArea, Locations, "circular_area", "Circular Area", AE_CIRCULAR_AREA, "radius", ["Name", "Latitude", "Longitude", "Radius"];
    City, Locations, "city", "City", BUILDING_2, "town", ["Name", "Region", "Country", "Latitude", "Longitude"];
    Country, Locations, "country", "Country", EARTH, "nation", ["Name", "Country Code", "Capital", "Notes"];
    CrimeScene, Locations, "crime_scene", "Crime Scene", FENCE, "criminal", ["Name", "Address", "Date", "Case Number", "Latitude", "Longitude", "Notes"];
    GPS, Locations, "gps", "GPS Coordinate", AE_GPS, "latitude longitude", ["Latitude", "Longitude", "Altitude", "Accuracy"];
    Harbor, Locations, "harbor", "Harbor", ANCHOR, "harbour port", ["Name", "Address", "City", "Country", "Latitude", "Longitude", "Notes"];
    Home, Locations, "home", "Home", HOUSE, "residence", ["Name", "Address", "City", "Country", "Occupants", "Notes"];
    Location, Locations, "location", "Location", AE_LOCATION, "place", ["Name", "City", "Country", "Latitude", "Longitude"];
    Office, Locations, "office", "Office", BUILDING, "workplace", ["Name", "Address", "City", "Country", "Latitude", "Longitude", "Notes"];
    Prison, Locations, "prison", "Prison", LOCK_KEYHOLE, "jail", ["Name", "Address", "City", "Country", "Latitude", "Longitude", "Notes"];
    Region, Locations, "region", "Region", MAP, "state province", ["Name", "Country", "Notes"];
    Shop, Locations, "shop", "Shop", STORE, "store retail", ["Name", "Address", "City", "Country", "Latitude", "Longitude", "Notes"];
    TrainStation, Locations, "train_station", "Train Station", TRAIN_FRONT, "railway", ["Name", "Address", "City", "Country", "Latitude", "Longitude", "Notes"];
    TransportHub, Locations, "transport_hub", "Transport Hub", SIGNPOST, "station", ["Name", "Address", "City", "Country", "Latitude", "Longitude", "Notes"];

    // ---- Malware ----
    AttackPattern, Malware, "attack_pattern", "Attack Pattern", CROSSHAIR, "mitre att&ck", ["Name", "ATT&CK ID", "Tactic", "Notes"];
    CVSS, Malware, "cvss", "CVSS", GAUGE, "score severity", ["Score", "Vector", "Version", "Notes"];
    EPSS, Malware, "epss", "EPSS", PERCENT, "exploit prediction", ["Score", "Percentile", "Date", "Notes"];
    Hash, Malware, "hash", "Hash", AE_HASH, "md5 sha1 sha256", ["Value", "Algorithm", "Source", "Notes"];
    MalwareInfrastructure, Malware, "malware_infrastructure", "Infrastructure", SERVER, "c2 command control", ["Name", "Type", "First Seen", "Last Seen", "Notes"];
    JARMFingerprint, Malware, "jarm_fingerprint", "JARM Fingerprint", FINGERPRINT_PATTERN, "tls", ["Fingerprint", "Host", "Notes"];
    Malware, Malware, "malware", "Malware", VIRUS, "virus trojan ransomware", ["Name", "Family", "Type", "Hash", "Notes"];
    MalwareFamily, Malware, "malware_family", "Malware Family", DNA, "", ["Name", "Type", "First Seen", "Notes"];
    MalwareSignature, Malware, "malware_signature", "Malware Signature", SIGNATURE, "yara detection", ["Name", "Engine", "Rule", "Notes"];
    TTP, Malware, "ttp", "TTP", TARGET, "tactics techniques procedures", ["Name", "Tactic", "Technique", "Procedure", "Notes"];

    // ---- People ----
    Businessman, People, "businessman", "Businessman", BRIEFCASE, "business person", ["Full Name", "Date of Birth", "Location", "Company", "Position", "Notes"];
    BusinessLeader, People, "business_leader", "Business Leader", USER_STAR, "ceo executive", ["Full Name", "Date of Birth", "Location", "Company", "Position", "Notes"];
    Child, People, "child", "Child", BABY, "minor", ["Full Name", "Date of Birth", "Location", "Guardian", "Notes"];
    BadGuy, People, "bad_guy", "Criminal", USER_X, "bad guy badguy", ["Full Name", "Date of Birth", "Location", "Known Aliases", "Offences", "Status", "Notes"];
    DrugDealer, People, "drug_dealer", "Drug Dealer", PILL, "criminal narcotics", ["Full Name", "Date of Birth", "Location", "Known Aliases", "Territory", "Status", "Notes"];
    Female, People, "female", "Female", VENUS, "woman", ["Full Name", "Date of Birth", "Location", "Notes"];
    GangLeader, People, "gang_leader", "Gang Leader", CROWN, "criminal", ["Full Name", "Date of Birth", "Location", "Gang", "Known Aliases", "Status", "Notes"];
    GangMember, People, "gang_member", "Gang Member", USERS, "criminal", ["Full Name", "Date of Birth", "Location", "Gang", "Role", "Status", "Notes"];
    GoodGuy, People, "good_guy", "Good Guy", USER_CHECK, "goodguy", ["Full Name", "Date of Birth", "Location", "Role", "Notes"];
    GovernmentOfficial, People, "government_official", "Government Official", LANDMARK, "politician", ["Full Name", "Date of Birth", "Location", "Agency", "Position", "Notes"];
    Judge, People, "judge", "Judge", GAVEL, "court", ["Full Name", "Date of Birth", "Location", "Court", "Jurisdiction", "Notes"];
    LawOfficer, People, "law_officer", "Law Officer", USER_SHIELD, "police law enforcement cop", ["Full Name", "Date of Birth", "Location", "Agency", "Rank", "Badge Number", "Notes"];
    Lawyer, People, "lawyer", "Lawyer", SCALE, "attorney solicitor", ["Full Name", "Date of Birth", "Location", "Firm", "Jurisdiction", "Notes"];
    Male, People, "male", "Male", MARS, "man", ["Full Name", "Date of Birth", "Location", "Notes"];
    MilitaryOfficer, People, "military_officer", "Military Officer", MEDAL, "soldier army", ["Full Name", "Date of Birth", "Location", "Branch", "Rank", "Unit", "Notes"];
    SexOffender, People, "sex_offender", "Sex Offender", USER_LOCK, "criminal", ["Full Name", "Date of Birth", "Location", "Registry ID", "Jurisdiction", "Status", "Notes"];
    Terrorist, People, "terrorist", "Terrorist", USER_EXCLAMATION_POINT, "criminal", ["Full Name", "Date of Birth", "Location", "Known Aliases", "Organization", "Status", "Notes"];
    TerroristLeader, People, "terrorist_leader", "Terrorist Leader", CHESS_KING, "criminal", ["Full Name", "Date of Birth", "Location", "Known Aliases", "Organization", "Status", "Notes"];
    Unsub, People, "unsub", "Unsub", USER_QUESTION_MARK, "unknown subject suspect criminal", ["Description", "Known Aliases", "Last Seen", "Location", "Notes"];

    // ---- Personal ----
    Alias, Personal, "alias", "Alias", AE_ALIAS, "username handle", ["Handle", "Platform", "First Seen", "Notes"];
    Document, Personal, "document", "Document", AE_DOCUMENT, "", ["Title", "URL", "Hash", "Notes"];
    EmailAddress, Personal, "email_address", "Email Address", AE_EMAIL, "mail", ["Address", "Domain", "Verified", "Source", "Notes"];
    File, Personal, "file", "File", AE_FILE, "", ["File Name", "Path", "Size", "Hash"];
    HashPassword, Personal, "hash_password", "Hash Password", KEY_ROUND, "credential", ["Hash", "Algorithm", "Source", "Notes"];
    Identifier, Personal, "identifier", "Identifier", BADGE_CHECK, "id", ["Value", "Type", "Source", "Notes"];
    Image, Personal, "image", "Image", AE_IMAGE, "photo picture", ["Title", "URL", "Width", "Height", "Notes"];
    InternalIdentifier, Personal, "internal_identifier", "Internal Identifier", BARCODE, "id", ["Value", "System", "Notes"];
    Name, Personal, "name", "Name", SIGNATURE, "", ["Name", "Language", "Notes"];
    OnlineIdentifier, Personal, "online_identifier", "Online Identifier", AT_SIGN, "id", ["Value", "Platform", "Source", "Notes"];
    Person, Personal, "person", "Person", AE_PERSON, "people human", ["Full Name", "Date of Birth", "Location", "Notes"];
    PhoneNumber, Personal, "phone_number", "Phone Number", AE_PHONE, "telephone", ["Number", "Country", "Carrier", "Type", "Notes"];
    PhoneNumberMobile, Personal, "phone_number_mobile", "Phone Number (Mobile)", SMARTPHONE, "cell", ["Number", "Country", "Carrier", "Notes"];
    PhoneNumberOffice, Personal, "phone_number_office", "Phone Number (Office)", BUILDING, "work", ["Number", "Extension", "Company", "Country", "Notes"];
    PhoneNumberResidential, Personal, "phone_number_residential", "Phone Number (Residential)", HOUSE, "home landline", ["Number", "Address", "Country", "Notes"];
    Phrase, Personal, "phrase", "Phrase", AE_PHRASE, "text", ["Text", "Language", "Source", "Notes"];
    PlaintextPassword, Personal, "plaintext_password", "Plaintext Password", RECTANGLE_ELLIPSIS, "credential", ["Password", "Source", "Notes"];
    Sentiment, Personal, "sentiment", "Sentiment", AE_SENTIMENT, "", ["Text", "Score", "Polarity", "Notes"];
    Tag, Personal, "tag", "Tag", TAG, "label", ["Text", "Notes"];

    // ---- SocialNetwork ----
    Affiliation, SocialNetwork, "affiliation", "Affiliation", AE_AFFILIATION, "profile account", ["Name", "Network", "Profile URL", "Notes"];
    AffiliationBebo, SocialNetwork, "affiliation_bebo", "Affiliation - Bebo", CIRCLE_USER, "profile account social", ["Name", "Username", "Profile URL", "Notes"];
    AffiliationDiscord, SocialNetwork, "affiliation_discord", "Affiliation - Discord", CIRCLE_USER, "profile account social", ["Name", "Username", "Profile URL", "Notes"];
    AffiliationDuolingo, SocialNetwork, "affiliation_duolingo", "Affiliation - Duolingo", CIRCLE_USER, "profile account social", ["Name", "Username", "Profile URL", "Notes"];
    AffiliationFacebook, SocialNetwork, "affiliation_facebook", "Affiliation - Facebook", CIRCLE_USER, "profile account social", ["Name", "Username", "Profile URL", "Notes"];
    AffiliationFitbit, SocialNetwork, "affiliation_fitbit", "Affiliation - Fitbit", CIRCLE_USER, "profile account social", ["Name", "Username", "Profile URL", "Notes"];
    AffiliationFlickr, SocialNetwork, "affiliation_flickr", "Affiliation - Flickr", CIRCLE_USER, "profile account social", ["Name", "Username", "Profile URL", "Notes"];
    AffiliationGitHub, SocialNetwork, "affiliation_github", "Affiliation - GitHub", CIRCLE_USER, "profile account social", ["Name", "Username", "Profile URL", "Notes"];
    AffiliationGoogle, SocialNetwork, "affiliation_google", "Affiliation - Google", CIRCLE_USER, "profile account social", ["Name", "Username", "Profile URL", "Notes"];
    AffiliationInstagram, SocialNetwork, "affiliation_instagram", "Affiliation - Instagram", CIRCLE_USER, "profile account social", ["Name", "Username", "Profile URL", "Notes"];
    AffiliationLinkedIn, SocialNetwork, "affiliation_linkedin", "Affiliation - LinkedIn", CIRCLE_USER, "profile account social", ["Name", "Username", "Profile URL", "Notes"];
    AffiliationMyspace, SocialNetwork, "affiliation_myspace", "Affiliation - Myspace", CIRCLE_USER, "profile account social", ["Name", "Username", "Profile URL", "Notes"];
    AffiliationNikeRunClub, SocialNetwork, "affiliation_nikerunclub", "Affiliation - Nike Run Club", CIRCLE_USER, "profile account social", ["Name", "Username", "Profile URL", "Notes"];
    AffiliationOK, SocialNetwork, "affiliation_ok", "Affiliation - OK", CIRCLE_USER, "profile account social", ["Name", "Username", "Profile URL", "Notes"];
    AffiliationOrkut, SocialNetwork, "affiliation_orkut", "Affiliation - Orkut", CIRCLE_USER, "profile account social", ["Name", "Username", "Profile URL", "Notes"];
    AffiliationPinterest, SocialNetwork, "affiliation_pinterest", "Affiliation - Pinterest", CIRCLE_USER, "profile account social", ["Name", "Username", "Profile URL", "Notes"];
    AffiliationQuora, SocialNetwork, "affiliation_quora", "Affiliation - Quora", CIRCLE_USER, "profile account social", ["Name", "Username", "Profile URL", "Notes"];
    AffiliationReddit, SocialNetwork, "affiliation_reddit", "Affiliation - Reddit", CIRCLE_USER, "profile account social", ["Name", "Username", "Profile URL", "Notes"];
    AffiliationRunkeeper, SocialNetwork, "affiliation_runkeeper", "Affiliation - Runkeeper", CIRCLE_USER, "profile account social", ["Name", "Username", "Profile URL", "Notes"];
    AffiliationRuntastic, SocialNetwork, "affiliation_runtastic", "Affiliation - Runtastic", CIRCLE_USER, "profile account social", ["Name", "Username", "Profile URL", "Notes"];
    AffiliationSkype, SocialNetwork, "affiliation_skype", "Affiliation - Skype", CIRCLE_USER, "profile account social", ["Name", "Username", "Profile URL", "Notes"];
    AffiliationSnapchat, SocialNetwork, "affiliation_snapchat", "Affiliation - Snapchat", CIRCLE_USER, "profile account social", ["Name", "Username", "Profile URL", "Notes"];
    AffiliationSpock, SocialNetwork, "affiliation_spock", "Affiliation - Spock", CIRCLE_USER, "profile account social", ["Name", "Username", "Profile URL", "Notes"];
    AffiliationStrava, SocialNetwork, "affiliation_strava", "Affiliation - Strava", CIRCLE_USER, "profile account social", ["Name", "Username", "Profile URL", "Notes"];
    AffiliationTelegram, SocialNetwork, "affiliation_telegram", "Affiliation - Telegram", CIRCLE_USER, "profile account social", ["Name", "Username", "Profile URL", "Notes"];
    AffiliationTikTok, SocialNetwork, "affiliation_tiktok", "Affiliation - TikTok", CIRCLE_USER, "profile account social", ["Name", "Username", "Profile URL", "Notes"];
    AffiliationTwitch, SocialNetwork, "affiliation_twitch", "Affiliation - Twitch", CIRCLE_USER, "profile account social", ["Name", "Username", "Profile URL", "Notes"];
    AffiliationTwitter, SocialNetwork, "affiliation_twitter", "Affiliation - Twitter", CIRCLE_USER, "profile account social", ["Name", "Username", "Profile URL", "Notes"];
    AffiliationVivino, SocialNetwork, "affiliation_vivino", "Affiliation - Vivino", CIRCLE_USER, "profile account social", ["Name", "Username", "Profile URL", "Notes"];
    AffiliationVKontakte, SocialNetwork, "affiliation_vkontakte", "Affiliation - VKontakte", CIRCLE_USER, "profile account social", ["Name", "Username", "Profile URL", "Notes"];
    AffiliationWeibo, SocialNetwork, "affiliation_weibo", "Affiliation - Weibo", CIRCLE_USER, "profile account social", ["Name", "Username", "Profile URL", "Notes"];
    AffiliationYouTube, SocialNetwork, "affiliation_youtube", "Affiliation - YouTube", CIRCLE_USER, "profile account social", ["Name", "Username", "Profile URL", "Notes"];
    FacebookObject, SocialNetwork, "facebook_object", "Facebook Object", THUMBS_UP, "post page", ["Object ID", "Type", "URL", "Notes"];
    Hashtag, SocialNetwork, "hashtag", "Hashtag", HASH, "tag trend", ["Hashtag", "Platform", "Notes"];
    Twit, SocialNetwork, "twit", "Tweet", AE_TWIT, "twit twitter post", ["Content", "Handle", "URL", "Date"];

    // ---- Technology ----
    BuiltWithRelationship, Technology, "built_with_relationship", "Built With Relationship", AE_BUILT_WITH_RELATIONSHIP, "", ["Name", "Category", "Notes"];
    BuiltWithTechnology, Technology, "built_with_technology", "Built With Technology", AE_BUILT_WITH_TECHNOLOGY, "", ["Technology", "Category", "Version", "Notes"];
    ETag, Technology, "etag", "ETag", BOOKMARK, "http header", ["Value", "URL", "Notes"];
    SSLCertificateHash, Technology, "ssl_certificate_hash", "SSL Certificate Hash", SHIELD_CHECK, "tls fingerprint", ["Hash", "Algorithm", "Notes"];
    SSLCertificateSerial, Technology, "ssl_certificate_serial", "SSL Certificate Serial", FILE_BADGE, "tls", ["Serial Number", "Issuer", "Notes"];

    // ---- Tracking ----
    BankAccount, Tracking, "bank_account", "Bank Account", LANDMARK, "iban", ["Account Number", "Bank", "Branch", "Account Holder", "Notes"];
    FlightNumber, Tracking, "flight_number", "Flight Number", TICKET, "plane", ["Flight Number", "Airline", "Origin", "Destination", "Date", "Notes"];
    IdentificationNumber, Tracking, "identification_number", "Identification Number", ID_CARD, "id ssn", ["Number", "Type", "Issuer", "Holder", "Notes"];
    PassportNumber, Tracking, "passport_number", "Passport Number", BOOK_USER, "id travel", ["Number", "Country", "Holder", "Expires", "Notes"];
    VehicleRegistration, Tracking, "vehicle_registration", "Vehicle Registration", RECTANGLE_HORIZONTAL, "license number plate", ["Registration", "Country", "Vehicle", "Owner", "Notes"];
    VinNumber, Tracking, "vin_number", "VIN Number", BARCODE, "vehicle identification", ["VIN", "Make", "Model", "Year", "Notes"];

    // ---- Transportation ----
    Bike, Transportation, "bike", "Bike", BIKE, "bicycle motorcycle", ["Name", "Make", "Model", "Registration", "Owner", "Notes"];
    Boat, Transportation, "boat", "Boat", SAILBOAT, "ship vessel", ["Name", "Registration", "Type", "Flag", "Owner", "Notes"];
    Bus, Transportation, "bus", "Bus", BUS, "coach", ["Name", "Operator", "Route", "Registration", "Notes"];
    Car, Transportation, "car", "Car", CAR, "vehicle automobile", ["Name", "Make", "Model", "Registration", "Owner", "Notes"];
    Plane, Transportation, "plane", "Plane", PLANE, "aircraft", ["Name", "Tail Number", "Model", "Operator", "Notes"];
    Train, Transportation, "train", "Train", TRAIN_FRONT, "rail", ["Name", "Operator", "Route", "Number", "Notes"];
    Transport, Transportation, "transport", "Transport", TRUCK, "vehicle", ["Name", "Type", "Registration", "Owner", "Notes"];

    // ---- Weapons ----
    Ammunition, Weapons, "ammunition", "Ammunition", CYLINDER, "bullets ammo", ["Name", "Caliber", "Quantity", "Notes"];
    BioWeapon, Weapons, "bio_weapon", "Biological Weapon", BIOHAZARD, "bioweapon wmd", ["Name", "Agent", "Quantity", "Notes"];
    Blade, Weapons, "blade", "Blade", SWORD, "knife", ["Name", "Type", "Make", "Model", "Serial Number", "Notes"];
    ChemicalWeapon, Weapons, "chemical_weapon", "Chemical Weapon", FLASK_CONICAL, "wmd", ["Name", "Agent", "Quantity", "Notes"];
    Explosive, Weapons, "explosive", "Explosive", FLAME, "bomb", ["Name", "Type", "Quantity", "Notes"];
    Gun, Weapons, "gun", "Gun", GUN, "firearm pistol rifle", ["Name", "Make", "Model", "Caliber", "Serial Number", "Notes"];
    IED, Weapons, "ied", "IED", BOMB, "improvised explosive device", ["Name", "Date Found", "Location", "Notes"];
    Missile, Weapons, "missile", "Missile", ROCKET, "rocket", ["Name", "Type", "Make", "Model", "Serial Number", "Notes"];
    NuclearWeapon, Weapons, "nuclear_weapon", "Nuclear Weapon", RADIATION, "wmd atomic", ["Name", "Type", "Origin", "Notes"];
    WMD, Weapons, "wmd", "WMD", SKULL, "weapon of mass destruction", ["Name", "Type", "Origin", "Notes"];
    Weapon, Weapons, "weapon", "Weapon", SWORDS, "arms", ["Name", "Type", "Make", "Model", "Serial Number", "Notes"];
}

impl EntityType {
    /// The name saved graphs and the gadget catalogue use (`IPv4Address`).
    pub fn name(self) -> String {
        format!("{self:?}")
    }

    pub fn from_name(name: &str) -> Option<EntityType> {
        serde_json::from_value(name.into()).ok()
    }

    /// The property that names a node of this type.
    pub fn primary_key(self) -> &'static str {
        self.property_keys()[0]
    }

    /// Starter property fields for a newly-dropped node. Values default to
    /// empty strings and are editable in the right sidebar property view.
    pub fn default_properties(self) -> IndexMap<String, String> {
        self.property_keys()
            .iter()
            .map(|k| (k.to_string(), String::new()))
            .collect()
    }

    /// Does this entity match a palette search? Every word of the query has
    /// to appear in the label, the category name or the keywords.
    pub fn matches(self, query: &str) -> bool {
        let haystack = format!(
            "{} {} {}",
            self.label(),
            self.category().label(),
            self.keywords()
        )
        .to_lowercase();
        query
            .to_lowercase()
            .split_whitespace()
            .all(|word| haystack.contains(word))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn slugs_round_trip_and_labels_are_unique() {
        let mut labels = HashSet::new();
        for &e in EntityType::ALL {
            assert_eq!(EntityType::from_str(e.as_str()), Some(e));
            assert!(labels.insert(e.label()), "duplicate label {}", e.label());
            assert!(!e.default_properties().is_empty());
            assert_eq!(EntityType::from_name(&e.name()), Some(e));
        }
    }

    #[test]
    fn every_category_has_entities() {
        for c in EntityCategory::ALL {
            assert!(EntityType::ALL.iter().any(|e| e.category() == c), "{c:?}");
        }
    }

    #[test]
    fn graphs_saved_before_the_catalogue_still_load() {
        // Every variant name that shipped in v0.1.0, plus the older spelling
        // of Organization.
        for name in [
            "AS", "Affiliation", "Alias", "Banner", "BuiltWithRelationship",
            "BuiltWithTechnology", "CircularArea", "Company", "DNSName", "DateTime",
            "Device", "Document", "Domain", "EmailAddress", "File", "GPS", "Hash",
            "IPv4Address", "Image", "Location", "MXRecord", "NSRecord", "Netblock",
            "Organization", "Organisation", "Person", "PhoneNumber", "Phrase", "Port",
            "Sentiment", "Service", "Twit", "URL", "UniqueIdentifier", "WebTitle",
            "Website",
        ] {
            let parsed = serde_json::from_str::<EntityType>(&format!("\"{name}\""));
            assert!(parsed.is_ok(), "{name} no longer loads");
        }
    }

    #[test]
    fn search_covers_labels_categories_and_keywords() {
        assert!(EntityType::BadGuy.matches("criminal"));
        assert!(EntityType::BadGuy.matches("bad guy"));
        assert!(EntityType::BadGuy.matches("  People "));
        assert!(EntityType::UniqueIdentifier.matches("unique identifier"));
        assert!(!EntityType::Website.matches("criminal"));
    }
}
