//! Companies, sanctions, documents, images, language, media and travel.

use crate::model::*;

pub const PROVIDERS: &[&Provider] = &[
    &OPENCORPORATES, &COMPANIESHOUSE, &OPENSANCTIONS, &ALEPH, &LITTLESIS, &OFFSHORE, &DOCUMENTCLOUD, &VISION, &TINEYE, &DEEPL, &TISANE,
    &ROSETTE, &DISCOGS, &TMDB, &FLIGHTAWARE, &SCAMADVISER, &ORBIS, &OPENDATABOT,
];

const OC_COMPANIES: &str = "results.companies[].company : name -> Company | Country=jurisdiction_code | Company Number=company_number | Jurisdiction=jurisdiction_code | Status=current_status | Incorporated=incorporation_date | Address=registered_address_in_full | URL=opencorporates_url";
const OC_OFFICERS: &str = "results.officers[].officer : name -> Person | Notes='{position}, {company.name}' | URL=opencorporates_url";
const OPENCORPORATES: Provider = Provider {
    id: "opencorporates",
    name: "OpenCorporates",
    about: "Company registers of more than 100 jurisdictions.",
    site: "https://opencorporates.com/api_accounts/new",
    base: "https://api.opencorporates.com/v0.4",
    query: "api_token=<key:token>",
    keys: &[key("token", "API token")],
    gadgets: &[
        rest("Companies with this name", "Organization Phrase", "/companies/search?per_page=100&q=<value>", OC_COMPANIES),
        rest("Companies at this address", "Location", "/companies/search?per_page=100&registered_address=<value>", OC_COMPANIES),
        rest("Company record", "Company", "/companies/<prop:Jurisdiction|lower>/<prop:Company Number>", "results.company : name -> @self | Status=current_status | Incorporated=incorporation_date | Dissolved=dissolution_date | Type=company_type | Address=registered_address_in_full | Industry=industry_codes[].industry_code.description | URL=opencorporates_url"),
        rest("Officers", "Company", "/companies/<prop:Jurisdiction|lower>/<prop:Company Number>", "results.company.officers[].officer : name -> Person | Notes='{position} {start_date} {end_date}'"),
        rest("Registered address", "Company", "/companies/<prop:Jurisdiction|lower>/<prop:Company Number>", "results.company : registered_address_in_full -> Location | Country=registered_address.country"),
        rest("Former names", "Company", "/companies/<prop:Jurisdiction|lower>/<prop:Company Number>", "results.company.previous_names[] : company_name -> Company | Notes='Former name until {con_date}'"),
        rest("Officers with this name", "Person Phrase", "/officers/search?per_page=100&q=<value>", OC_OFFICERS),
        rest("Companies this person serves", "Person", "/officers/search?per_page=100&q=<value>", "results.officers[].officer : company.name -> Company | Company Number=company.company_number | Jurisdiction=company.jurisdiction_code | Notes=position"),
    ],
    ..Provider::NEW
};

const COMPANIESHOUSE: Provider = Provider {
    id: "companieshouse",
    name: "UK Companies House",
    about: "The official UK company register. The key is free.",
    site: "https://developer.company-information.service.gov.uk/manage-applications",
    base: "https://api.company-information.service.gov.uk",
    basic: Some(("<key:api_key>", "")),
    keys: &[key("api_key", "API key")],
    gadgets: &[
        rest("Companies with this name", "Organization Phrase", "/search/companies?items_per_page=<limit>&q=<value>", "items[] : title -> Company | Country='United Kingdom' | Company Number=company_number | Status=company_status | Incorporated=date_of_creation | Address=address_snippet"),
        rest("Officers with this name", "Person Phrase", "/search/officers?items_per_page=<limit>&q=<value>", "items[] : title -> Person | Location=address_snippet | Notes=description | Officer Link=links.self"),
        rest("Company record", "Company", "/company/<prop:Company Number>", ". : company_name -> @self | Status=company_status | Incorporated=date_of_creation | Dissolved=date_of_cessation | Type=type | SIC Codes=sic_codes ; registered_office_address : '{address_line_1} {address_line_2} {locality} {postal_code}' -> Location | City=locality | Country=country"),
        rest("Officers", "Company", "/company/<prop:Company Number>/officers?items_per_page=100", "items[] : name -> Person | Date of Birth='{date_of_birth.year}-{date_of_birth.month}' | Notes='{officer_role}, {nationality}, appointed {appointed_on}'"),
        rest("People with control", "Company", "/company/<prop:Company Number>/persons-with-significant-control", "items[] : name -> Person | Notes=natures_of_control"),
        rest("Filings", "Company", "/company/<prop:Company Number>/filing-history?items_per_page=100", "items[] : '{date} {description}' -> Document | Notes=category"),
        rest("Appointments", "Person", "https://api.company-information.service.gov.uk<prop:Officer Link|raw>", "items[] : appointed_to.company_name -> Company | Company Number=appointed_to.company_number | Notes=officer_role"),
    ],
    ..Provider::NEW
};

const OS_OUT: &str = "results[schema=Person] : caption -> Person | Date of Birth=properties.birthDate | OpenSanctions ID=id | Notes=properties.topics ; results[schema=Company] : caption -> Company | Country=properties.jurisdiction | OpenSanctions ID=id | Notes=properties.topics ; results[schema=Organization] : caption -> Organization | OpenSanctions ID=id | Notes=properties.topics ; results[schema=LegalEntity] : caption -> Organization | OpenSanctions ID=id | Notes=properties.topics ; results[schema=PublicBody] : caption -> Organization | OpenSanctions ID=id ; results[schema=Vessel] : caption -> Boat | Registration=properties.imoNumber | Flag=properties.flag | OpenSanctions ID=id ; results[schema=Airplane] : caption -> Plane | OpenSanctions ID=id ; results[schema=CryptoWallet] : properties.publicKey -> CryptocurrencyAddress | Currency=properties.currency | OpenSanctions ID=id";
const OS_ONE: &str = "/entities/<prop:OpenSanctions ID>";
const OS_IN: &str = "Person Organization Boat Plane";
const OPENSANCTIONS: Provider = Provider {
    id: "opensanctions",
    name: "OpenSanctions",
    about: "Sanctions lists and politically exposed people.",
    site: "https://www.opensanctions.org/api/",
    base: "https://api.opensanctions.org",
    headers: &[("Authorization", "ApiKey <key:api_key>")],
    keys: &[key("api_key", "API key")],
    gadgets: &[
        rest("Listed people", "Person", "/search/default?limit=<limit>&schema=Person&q=<value>", OS_OUT),
        rest("Listed organizations", "Organization", "/search/default?limit=<limit>&schema=Organization&q=<value>", OS_OUT),
        rest("Listed companies", "Company", "/search/default?limit=<limit>&schema=Company&q=<value>", OS_OUT),
        rest("Listed ships", "Boat", "/search/default?limit=<limit>&schema=Vessel&q=<value>", OS_OUT),
        rest("Holders of this passport", "PassportNumber IdentificationNumber", "/search/default?limit=<limit>&q=<value|phrase>", OS_OUT),
        rest("Listed wallets", "CryptocurrencyAddress", "/search/default?limit=<limit>&q=<value|phrase>", OS_OUT),
        rest("Listed at this address", "Location", "/search/default?limit=<limit>&q=<value|phrase>", OS_OUT),
        rest("Search everything", "Phrase EmailAddress PhoneNumber Alias", "/search/default?limit=<limit>&q=<value>", OS_OUT),
        rest("Record details", OS_IN, OS_ONE, ". : caption -> @self | Topics=properties.topics | Aliases=properties.alias | Date of Birth=properties.birthDate | Nationality=properties.nationality | Positions=properties.position | First Seen=first_seen | Datasets=datasets"),
        rest("Sanctions", OS_IN, OS_ONE, "properties.sanctions[] : '{properties.authority} {properties.program}' -> Incident | Date=properties.startDate | Notes=properties.reason"),
        rest("Family", "Person", OS_ONE, "properties.familyPerson[].properties.relative[] : caption -> Person | OpenSanctions ID=id ; properties.familyRelative[].properties.person[] : caption -> Person | OpenSanctions ID=id"),
        rest("Associates", "Person", OS_ONE, "properties.associates[].properties.associate[] : caption -> Person | OpenSanctions ID=id ; properties.associations[].properties.person[] : caption -> Person | OpenSanctions ID=id"),
        rest("Directorships and memberships", "Person Organization", OS_ONE, "properties.directorshipDirector[].properties.organization[] : caption -> Company | OpenSanctions ID=id ; properties.membershipMember[].properties.organization[] : caption -> Organization | OpenSanctions ID=id ; properties.employers[].properties.employer[] : caption -> Organization | OpenSanctions ID=id"),
        rest("Directors, members and staff", "Organization", OS_ONE, "properties.directorshipOrganization[].properties.director[] : caption -> Person | OpenSanctions ID=id ; properties.membershipOrganization[].properties.member[] : caption -> Person | OpenSanctions ID=id ; properties.employees[].properties.employee[] : caption -> Person | OpenSanctions ID=id"),
        rest("Assets and subsidiaries", "Person Organization", OS_ONE, "properties.ownershipOwner[].properties.asset[] : caption -> Company | OpenSanctions ID=id ; properties.subsidiaries[] : caption -> Company | OpenSanctions ID=id"),
        rest("Owners and parents", OS_IN, OS_ONE, "properties.ownershipAsset[].properties.owner[] : caption -> Organization | OpenSanctions ID=id ; properties.parent[] : caption -> Company | OpenSanctions ID=id ; properties.owner[] : caption -> Organization | OpenSanctions ID=id ; properties.operator[] : caption -> Organization | OpenSanctions ID=id"),
        rest("Agents and clients", "Person Organization", OS_ONE, "properties.agencyClient[].properties.agent[] : caption -> Organization | OpenSanctions ID=id ; properties.agentRepresentation[].properties.client[] : caption -> Organization | OpenSanctions ID=id"),
        rest("Ships and aircraft", "Person Organization", OS_ONE, "properties.vessels[] : caption -> Boat | OpenSanctions ID=id ; properties.vehiclesOwned[] : caption -> Transport | OpenSanctions ID=id ; properties.vehiclesOperated[] : caption -> Transport | OpenSanctions ID=id"),
        rest("Contact details", "Person Organization", OS_ONE, "properties.email -> EmailAddress ; properties.phone -> PhoneNumber ; properties.website -> URL ; properties.address -> Location ; properties.addressEntity[].caption -> Location"),
        rest("Identity documents", "Person Organization", OS_ONE, "properties.passportNumber -> PassportNumber ; properties.idNumber -> IdentificationNumber ; properties.taxNumber -> IdentificationNumber | Type='Tax' ; properties.registrationNumber -> IdentificationNumber | Type='Registration'"),
        rest("Crypto wallets and securities", "Person Organization", OS_ONE, "properties.cryptoWallets[] : properties.publicKey -> CryptocurrencyAddress | Currency=properties.currency ; properties.securities[] : caption -> Identifier | Type='Security'"),
        rest("Sources", OS_IN, OS_ONE, "properties.sourceUrl -> URL"),
    ],
    ..Provider::NEW
};

const AL_OUT: &str = "results[schema=Person] : caption -> Person | Date of Birth=properties.birthDate | Aleph ID=id | URL=links.ui | Notes=collection.label ; results[schema=Company] : caption -> Company | Country=properties.jurisdiction | Aleph ID=id | URL=links.ui | Notes=collection.label ; results[schema=Organization] : caption -> Organization | Aleph ID=id | URL=links.ui | Notes=collection.label ; results[schema=LegalEntity] : caption -> Organization | Aleph ID=id | URL=links.ui | Notes=collection.label ; results[schema=Vessel] : caption -> Boat | Aleph ID=id | URL=links.ui ; results[schema=Pages] : caption -> Document | URL=links.ui | Aleph ID=id | Notes=collection.label ; results[schema=Email] : caption -> ConversationEmail | Aleph ID=id ; results[schema=HyperText] : caption -> Document | URL=links.ui | Aleph ID=id ; results[schema=PlainText] : caption -> Document | URL=links.ui | Aleph ID=id ; results[schema=Workbook] : caption -> Document | URL=links.ui | Aleph ID=id ; results[schema=Article] : caption -> Document | URL=links.ui | Aleph ID=id";
const AL_ONE: &str = "/entities/<prop:Aleph ID>";
const AL_HAS: &str = "Person Organization Document Boat ConversationEmail";
const AL_Q: &str = "Person Organization Phrase Alias EmailAddress PhoneNumber Location Domain";
macro_rules! aleph {
    ($label:literal, $category:literal) => {
        rest($label, AL_Q, concat!("/entities?limit=<limit>&filter:schemata=Thing&filter:collection.category=", $category, "&q=<value|phrase>"), AL_OUT)
    };
}
const ALEPH: Provider = Provider {
    id: "aleph",
    name: "OCCRP Aleph",
    about: "Public records and leaks for investigators. Free account needed.",
    site: "https://aleph.occrp.org/settings",
    base: "https://aleph.occrp.org/api/2",
    headers: &[("Authorization", "ApiKey <key:api_key>")],
    keys: &[key("api_key", "API key")],
    gadgets: &[
        rest("Search everything", AL_Q, "/entities?limit=<limit>&filter:schemata=Thing&q=<value|phrase>", AL_OUT),
        aleph!("Search news", "news"),
        aleph!("Search leaks", "leak"),
        aleph!("Search land registers", "land"),
        aleph!("Search gazettes", "gazette"),
        aleph!("Search court records", "court"),
        aleph!("Search company registers", "company"),
        aleph!("Search sanctions lists", "sanctions"),
        aleph!("Search procurement", "procurement"),
        aleph!("Search financial records", "finance"),
        aleph!("Search grey literature", "grey"),
        aleph!("Search document libraries", "library"),
        aleph!("Search licences", "license"),
        aleph!("Search regulatory filings", "regulatory"),
        aleph!("Search persons of interest", "poi"),
        aleph!("Search customs records", "customs"),
        aleph!("Search population records", "census"),
        aleph!("Search transport registers", "transport"),
        rest("Connected records", AL_HAS, "/entities/<prop:Aleph ID>/expand?limit=<limit>", "results[].entities[schema=Person] : caption -> Person | Aleph ID=id ; results[].entities[schema=Company] : caption -> Company | Aleph ID=id ; results[].entities[schema=Organization] : caption -> Organization | Aleph ID=id ; results[].entities[schema=LegalEntity] : caption -> Organization | Aleph ID=id ; results[].entities[schema=Address] : caption -> Location"),
        rest("Contact details", AL_HAS, AL_ONE, "properties.email -> EmailAddress ; properties.phone -> PhoneNumber ; properties.website -> URL ; properties.address -> Location ; properties.country -> Country ; properties.jurisdiction -> Country ; properties.nationality -> Country ; properties.ibanMentioned -> BankAccount"),
        rest("Record details", AL_HAS, AL_ONE, ". : caption -> @self | Date of Birth=properties.birthDate | Date of Death=properties.deathDate | Incorporated=properties.incorporationDate | Dissolved=properties.dissolutionDate | Written=properties.authoredAt | Published=properties.publishedAt | Date=properties.date | Status=properties.status | Checksum=properties.contentHash | Flag=properties.flag"),
        rest("Links and sources", AL_HAS, AL_ONE, "links.ui -> URL | Title='Aleph page' ; properties.sourceUrl -> URL | Title='Source' ; properties.publisherUrl -> URL | Title='Publisher' ; properties.opencorporatesUrl -> URL | Title='OpenCorporates' ; properties.wikipediaUrl -> URL | Title='Wikipedia'"),
        rest("Mentioned in this document", "Document ConversationEmail", AL_ONE, "properties.peopleMentioned -> Person ; properties.companiesMentioned -> Company ; properties.namesMentioned -> Phrase ; properties.emailMentioned -> EmailAddress ; properties.phoneMentioned -> PhoneNumber ; properties.ipMentioned -> IPv4Address ; properties.locationMentioned -> Location ; properties.detectedCountry -> Country ; properties.ibanMentioned -> BankAccount"),
        rest("Records sharing details", AL_HAS, "/entities/<prop:Aleph ID>/tags", "results[] : value -> Phrase | Source=field | Notes='{count} records'"),
        rest("Similar records", AL_HAS, "/entities/<prop:Aleph ID>/similar?limit=<limit>", "results[].entity[schema=Person] : caption -> Person | Aleph ID=id ; results[].entity[schema=Company] : caption -> Company | Aleph ID=id ; results[].entity[schema=Organization] : caption -> Organization | Aleph ID=id"),
    ],
    ..Provider::NEW
};

const LS_OUT: &str = "data[].attributes[primary_ext=Person] : name -> Person | LittleSis ID=id | Notes=blurb ; data[].attributes[primary_ext=Org] : name -> Organization | LittleSis ID=id | Notes=blurb";
macro_rules! sis {
    ($label:literal, $category:literal) => {
        rest($label, "Person Organization Phrase", concat!("/entities/<prop:LittleSis ID>/connections?category_id=", $category), LS_OUT)
    };
}
const LITTLESIS: Provider = Provider {
    id: "littlesis",
    name: "LittleSis",
    about: "Ties between powerful people and organizations. Free, no key.",
    site: "https://littlesis.org/api",
    base: "https://littlesis.org/api",
    gadgets: &[
        rest("Find in LittleSis", "Person Organization Phrase", "/entities/search?q=<value>", LS_OUT),
        rest("People with this name", "Person", "/entities/search?q=<value>", "data[].attributes[primary_ext=Person] : name -> Person | LittleSis ID=id | Notes=blurb"),
        rest("Organizations with this name", "Organization", "/entities/search?q=<value>", "data[].attributes[primary_ext=Org] : name -> Organization | LittleSis ID=id | Notes=blurb"),
        rest("All connections", "Person Organization Phrase", "/entities/<prop:LittleSis ID>/connections", LS_OUT),
        sis!("Positions", "1"),
        sis!("Education", "2"),
        sis!("Memberships", "3"),
        sis!("Family", "4"),
        sis!("Donations", "5"),
        sis!("Transactions", "6"),
        sis!("Lobbying", "7"),
        sis!("Social ties", "8"),
        sis!("Professional ties", "9"),
        sis!("Ownership", "10"),
        sis!("Hierarchy", "11"),
        sis!("Other ties", "12"),
    ],
    ..Provider::NEW
};

const OFFSHORE: Provider = Provider {
    id: "icij",
    name: "ICIJ Offshore Leaks",
    about: "Offshore companies from the Panama, Paradise and Pandora papers. Free, no key.",
    site: "https://offshoreleaks.icij.org/docs/reconciliation",
    base: "https://offshoreleaks.icij.org/api/v1",
    gadgets: &[
        rest("Offshore entities", "Organization Phrase", r#"POST /reconcile << {"queries":{"q0":{"query":"<value>","type":"Entity"}}}"#, "q0.result[] : name -> Company | URL='https://offshoreleaks.icij.org/nodes/{id}' | Notes='ICIJ, match {score}'"),
        rest("Offshore officers", "Person Phrase", r#"POST /reconcile << {"queries":{"q0":{"query":"<value>","type":"Officer"}}}"#, "q0.result[] : name -> Person | URL='https://offshoreleaks.icij.org/nodes/{id}' | Notes='ICIJ, match {score}'"),
        rest("Offshore intermediaries", "Organization Person", r#"POST /reconcile << {"queries":{"q0":{"query":"<value>","type":"Intermediary"}}}"#, "q0.result[] : name -> Organization | URL='https://offshoreleaks.icij.org/nodes/{id}' | Notes='ICIJ, match {score}'"),
        rest("Offshore addresses", "Location", r#"POST /reconcile << {"queries":{"q0":{"query":"<value>","type":"Address"}}}"#, "q0.result[] : name -> Location | URL='https://offshoreleaks.icij.org/nodes/{id}' | Notes='ICIJ, match {score}'"),
    ],
    ..Provider::NEW
};

const DOCUMENTCLOUD: Provider = Provider {
    id: "documentcloud",
    name: "DocumentCloud",
    about: "Source documents published by newsrooms. Free, no key.",
    site: "https://www.documentcloud.org/help/search",
    base: "https://api.www.documentcloud.org/api",
    gadgets: &[rest("Documents that mention it", "Person Organization Phrase Location EmailAddress PhoneNumber Alias", "/documents/search/?per_page=<limit>&q=<value|phrase>", "results[] : title -> Document | URL=canonical_url | Hash=file_hash | Notes='{created_at} {source}'")],
    ..Provider::NEW
};

macro_rules! vision {
    ($feature:literal) => {
        concat!(r#"POST /images:annotate << {"requests":[{"image":{"source":{"imageUri":"<prop:URL>"}},"features":[{"type":""#, $feature, r#"","maxResults":50}]}]}"#)
    };
}
const VISION: Provider = Provider {
    id: "vision",
    name: "Google Cloud Vision",
    about: "Reads text, landmarks and matches in an image link.",
    site: "https://console.cloud.google.com/apis/credentials",
    base: "https://vision.googleapis.com/v1",
    query: "key=<key:api_key>",
    keys: &[key("api_key", "API key")],
    gadgets: &[
        rest("Text in this image", "Image", vision!("TEXT_DETECTION"), "responses[].textAnnotations[0] : description -> Phrase | Language=locale | Source='Image text'"),
        rest("Landmarks", "Image", vision!("LANDMARK_DETECTION"), "responses[].landmarkAnnotations[] : description -> Location | Latitude=locations[0].latLng.latitude | Longitude=locations[0].latLng.longitude"),
        rest("Labels", "Image", vision!("LABEL_DETECTION"), "responses[].labelAnnotations[].description -> Tag"),
        rest("Logos", "Image", vision!("LOGO_DETECTION"), "responses[].logoAnnotations[].description -> Organization"),
        rest("Unsafe content check", "Image", vision!("SAFE_SEARCH_DETECTION"), "responses[].safeSearchAnnotation : adult -> @self | Adult=adult | Violence=violence | Medical=medical | Racy=racy | Edited=spoof"),
        rest("Identical images", "Image", vision!("WEB_DETECTION"), "responses[].webDetection.fullMatchingImages[] : url -> Image | URL=url"),
        rest("Partly matching images", "Image", vision!("WEB_DETECTION"), "responses[].webDetection.partialMatchingImages[] : url -> Image | URL=url"),
        rest("Similar images", "Image", vision!("WEB_DETECTION"), "responses[].webDetection.visuallySimilarImages[] : url -> Image | URL=url"),
        rest("Pages showing this image", "Image", vision!("WEB_DETECTION"), "responses[].webDetection.pagesWithMatchingImages[] : url -> URL | Title=pageTitle"),
        rest("Topics", "Image", vision!("WEB_DETECTION"), "responses[].webDetection.webEntities[].description -> Phrase"),
    ],
    ..Provider::NEW
};

const TINEYE: Provider = Provider {
    id: "tineye",
    name: "TinEye",
    about: "Reverse image search.",
    site: "https://services.tineye.com/TinEyeAPI",
    base: "https://api.tineye.com/rest",
    headers: &[("x-api-key", "<key:api_key>")],
    keys: &[key("api_key", "API key")],
    gadgets: &[
        rest("Copies of this image", "Image", "/search/?limit=<limit>&image_url=<prop:URL>", "results.matches[] : image_url -> Image | URL=image_url | Width=width | Height=height | Notes='{domain}, match {score}'"),
        rest("Pages showing this image", "Image", "/search/?limit=<limit>&image_url=<prop:URL>", "results.matches[].backlinks[] : backlink -> URL | Notes='Found {crawl_date}'"),
        rest("Sites showing this image", "Image", "/search/?limit=<limit>&image_url=<prop:URL>", "results.matches[].domain -> Domain"),
    ],
    ..Provider::NEW
};

const TEXTS: &str = "Phrase Document Name Twit Sentiment";
const DEEPL: Provider = Provider {
    id: "deepl",
    name: "DeepL",
    about: "Translation.",
    site: "https://www.deepl.com/your-account/keys",
    base: "https://<key:host=api-free.deepl.com>/v2",
    headers: &[("Authorization", "DeepL-Auth-Key <key:api_key>")],
    keys: &[key("api_key", "API key"), key("host", "Server (paid plans: api.deepl.com)").plain().optional()],
    gadgets: &[
        rest("Translate", TEXTS, r#"POST /translate << {"text":["<value>"],"target_lang":"<prop:Target Language|upper>"}"#, "translations[] : text -> Phrase | Source='DeepL' | Notes='From {detected_source_language}'").ask(&["Target Language"]),
        rest("Translate a property", "*", r#"POST /translate << {"text":["<prop:Text To Translate>"],"target_lang":"<prop:Target Language|upper>"}"#, "translations[] : text -> Phrase | Source='DeepL' | Notes='From {detected_source_language}'").ask(&["Text To Translate", "Target Language"]),
        rest("Detect language", TEXTS, r#"POST /translate << {"text":["<value>"],"target_lang":"EN-GB"}"#, "translations[] : detected_source_language -> @self | Language=detected_source_language"),
    ],
    ..Provider::NEW
};

const TISANE_REQ: &str = r#"POST /parse << {"language":"<prop:Language Code|lower>","content":"<value>","settings":{"snippets":true}}"#;
const TISANE: Provider = Provider {
    id: "tisane",
    name: "Tisane",
    about: "Finds abuse, names and opinions in text.",
    site: "https://dev.tisane.ai/",
    base: "https://api.tisane.ai",
    headers: &[("Ocp-Apim-Subscription-Key", "<key:api_key>")],
    keys: &[key("api_key", "Subscription key")],
    gadgets: &[
        rest("Abusive content", TEXTS, TISANE_REQ, "abuse[] : text -> Tag | Notes='{type}, {severity}'").ask(&["Language Code"]),
        rest("Names and details", TEXTS, TISANE_REQ, "entities_summary[type=person].name -> Person ; entities_summary[type=organization].name -> Organization ; entities_summary[type=place].name -> Location ; entities_summary[type=phone].name -> PhoneNumber ; entities_summary[type=email].name -> EmailAddress ; entities_summary[type=url].name -> URL ; entities_summary[type=username].name -> Alias ; entities_summary[type=crypto].name -> CryptocurrencyAddress ; entities_summary[type=software].name -> Software").ask(&["Language Code"]),
        rest("Sentiment", TEXTS, TISANE_REQ, "sentiment_expressions[] : text -> Sentiment | Polarity=polarity | Notes=targets").ask(&["Language Code"]),
    ],
    ..Provider::NEW
};

const ROSETTE: Provider = Provider {
    id: "rosette",
    name: "Babel Street Text Analytics (Rosette)",
    about: "Names, language, sentiment and topics in text.",
    site: "https://developer.babelstreet.com/",
    base: "https://analytics.babelstreet.com/rest/v1",
    headers: &[("X-BabelStreetAPI-Key", "<key:api_key>")],
    keys: &[key("api_key", "API key")],
    gadgets: &[
        rest("Names and details", TEXTS, r#"POST /entities << {"content":"<value>"}"#, "entities[type=PERSON] : normalized -> Person ; entities[type=ORGANIZATION] : normalized -> Organization ; entities[type=LOCATION] : normalized -> Location ; entities[type=IDENTIFIER:EMAIL] : normalized -> EmailAddress ; entities[type=IDENTIFIER:PHONE_NUMBER] : normalized -> PhoneNumber ; entities[type=IDENTIFIER:URL] : normalized -> URL"),
        rest("Language", TEXTS, r#"POST /language << {"content":"<value>"}"#, "languageDetections[0] : language -> @self | Language=language | Confidence=confidence"),
        rest("Sentiment", TEXTS, r#"POST /sentiment << {"content":"<value>"}"#, "document : label -> Sentiment | Score=confidence | Polarity=label"),
        rest("Topics", TEXTS, r#"POST /topics << {"content":"<value>"}"#, "concepts[].phrase -> Phrase ; keyphrases[].phrase -> Tag"),
    ],
    ..Provider::NEW
};

const DISCOGS: Provider = Provider {
    id: "discogs",
    name: "Discogs",
    about: "Recorded music: artists, labels and releases.",
    site: "https://www.discogs.com/settings/developers",
    base: "https://api.discogs.com",
    headers: &[("Authorization", "Discogs token=<key:token>")],
    keys: &[key("token", "Personal access token")],
    gadgets: &[
        rest("Artists", "Person Alias Phrase", "/database/search?per_page=<limit>&type=artist&q=<value>", "results[] : title -> Alias | Platform='Discogs' | Discogs Artist=id | URL='https://www.discogs.com{uri}'"),
        rest("Labels", "Organization Phrase", "/database/search?per_page=<limit>&type=label&q=<value>", "results[] : title -> Company | Industry='Record label' | Discogs Label=id"),
        rest("Releases", "Phrase", "/database/search?per_page=<limit>&type=release&q=<value>", "results[] : title -> Phrase | Source='Discogs release' | Discogs Release=id | Notes='{year} {country}'"),
        rest("Main releases", "Phrase", "/database/search?per_page=<limit>&type=master&q=<value>", "results[] : title -> Phrase | Source='Discogs master' | Discogs Master=id | Notes='{year} {country}'"),
        rest("Artist profile", "Alias", "/artists/<prop:Discogs Artist>", ". : name -> @self | Notes=profile ; realname -> Person ; urls -> URL"),
        rest("Artist aliases and members", "Alias", "/artists/<prop:Discogs Artist>", "aliases[] : name -> Alias | Platform='Discogs' | Discogs Artist=id ; members[] : name -> Alias | Platform='Discogs' | Discogs Artist=id ; groups[] : name -> Alias | Platform='Discogs' | Discogs Artist=id ; namevariations -> Alias"),
        rest("Artist releases", "Alias", "/artists/<prop:Discogs Artist>/releases?per_page=<limit>", "releases[type=release] : title -> Phrase | Source='Discogs release' | Discogs Release=id | Notes=year ; releases[type=master] : title -> Phrase | Source='Discogs master' | Discogs Master=id | Notes=year"),
        rest("Label details", "Company", "/labels/<prop:Discogs Label>", ". : name -> @self | Notes=profile | Contact=contact_info ; urls -> URL ; sublabels[] : name -> Company | Discogs Label=id ; parent_label : name -> Company | Discogs Label=id"),
        rest("Label releases", "Company", "/labels/<prop:Discogs Label>/releases?per_page=<limit>", "releases[] : title -> Phrase | Source='Discogs release' | Discogs Release=id | Notes='{artist} {year}'"),
        rest("Release details", "Phrase", "/releases/<prop:Discogs Release>", "artists[] : name -> Alias | Platform='Discogs' | Discogs Artist=id ; labels[] : name -> Company | Discogs Label=id ; genres -> Tag ; styles -> Tag ; country -> Country"),
        rest("Main release details", "Phrase", "/masters/<prop:Discogs Master>", "artists[] : name -> Alias | Platform='Discogs' | Discogs Artist=id ; genres -> Tag ; styles -> Tag"),
        rest("Versions of this release", "Phrase", "/masters/<prop:Discogs Master>/versions?per_page=<limit>", "versions[] : title -> Phrase | Source='Discogs release' | Discogs Release=id | Notes='{format} {country} {released}'"),
    ],
    ..Provider::NEW
};

const TMDB: Provider = Provider {
    id: "tmdb",
    name: "The Movie Database",
    about: "Films, directors and cast.",
    site: "https://www.themoviedb.org/settings/api",
    base: "https://api.themoviedb.org/3",
    query: "api_key=<key:api_key>",
    keys: &[key("api_key", "API key")],
    gadgets: &[
        rest("Films with this title", "Phrase", "/search/movie?query=<value>", "results[] : title -> Phrase | Source='TMDB film' | TMDB Film=id | Notes='{release_date} {overview}'"),
        rest("People with this name", "Person", "/search/person?query=<value>", "results[] : name -> @self | TMDB Person=id | Known For=known_for[].title"),
        rest("Directors", "Phrase", "/movie/<prop:TMDB Film>/credits", "crew[job=Director] : name -> Person | TMDB Person=id | Notes='Director'"),
        rest("Cast", "Phrase", "/movie/<prop:TMDB Film>/credits", "cast[] : name -> Person | TMDB Person=id | Notes='Plays {character}'"),
        rest("Films of this person", "Person", "/person/<prop:TMDB Person>/movie_credits", "cast[] : title -> Phrase | Source='TMDB film' | TMDB Film=id | Notes=character ; crew[] : title -> Phrase | Source='TMDB film' | TMDB Film=id | Notes=job"),
    ],
    ..Provider::NEW
};

macro_rules! flights {
    ($label:literal, $path:literal, $list:literal) => {
        rest($label, "Airport", concat!("/airports/<prop:IATA Code>/flights/", $path, "?max_pages=1"), concat!($list, "[] : ident -> FlightNumber | Airline=operator | Origin=origin.code | Destination=destination.code | Date=scheduled_out | Flight ID=fa_flight_id"))
    };
}
const FLIGHTAWARE: Provider = Provider {
    id: "flightaware",
    name: "FlightAware AeroAPI",
    about: "Flights, airports and aircraft owners.",
    site: "https://www.flightaware.com/aeroapi/portal/",
    base: "https://aeroapi.flightaware.com/aeroapi",
    headers: &[("x-apikey", "<key:api_key>")],
    keys: &[key("api_key", "API key")],
    gadgets: &[
        rest("Recent flights", "FlightNumber", "/flights/<value>", "flights[] : '{ident} {scheduled_out}' -> FlightNumber | Airline=operator | Origin=origin.code | Destination=destination.code | Date=scheduled_out | Flight ID=fa_flight_id | Notes=status"),
        rest("Flight details", "FlightNumber", "/flights/<value>", "flights[0] : ident -> @self | Airline=operator | Origin=origin.name | Destination=destination.name | Date=scheduled_out | Aircraft=aircraft_type | Status=status | Flight ID=fa_flight_id"),
        rest("Airports", "FlightNumber", "/flights/<value>", "flights[0].origin : name -> Airport | IATA Code=code_iata | City=city ; flights[0].destination : name -> Airport | IATA Code=code_iata | City=city"),
        rest("Aircraft", "FlightNumber", "/flights/<value>", "flights[] : registration -> Plane | Tail Number=registration | Model=aircraft_type | Operator=operator"),
        rest("Scheduled flights", "FlightNumber", "/schedules/<prop:From Date>/<prop:To Date>?flight_number=<value|digits>", "scheduled[] : ident -> FlightNumber | Origin=origin | Destination=destination | Date=scheduled_out").ask(&["From Date", "To Date"]),
        rest("Route", "FlightNumber", "/flights/<prop:Flight ID>/route", "fixes[] : name -> Location | Latitude=latitude | Longitude=longitude"),
        rest("Flights of this aircraft", "Plane", "/flights/<prop:Tail Number>", "flights[] : ident -> FlightNumber | Origin=origin.code | Destination=destination.code | Date=scheduled_out | Flight ID=fa_flight_id"),
        rest("Owner", "Plane", "/aircraft/<prop:Tail Number>/owner", "owner : name -> Organization | Address=location | Notes=website"),
        rest("Operator details", "Organization", "/operators/<value>", ". : name -> @self | IATA=iata | ICAO=icao | Country=country | Phone=phone | URL=url ; location -> Location ; phone -> PhoneNumber ; url -> URL"),
        rest("Airport details", "Airport", "/airports/<prop:IATA Code>", ". : name -> @self | City=city | Country=country_code | Latitude=latitude | Longitude=longitude | Timezone=timezone | URL=wiki_url"),
        flights!("Arrivals", "arrivals", "arrivals"),
        flights!("Departures", "departures", "departures"),
        flights!("Scheduled arrivals", "scheduled_arrivals", "scheduled_arrivals"),
        flights!("Scheduled departures", "scheduled_departures", "scheduled_departures"),
        rest("Nearby airports", "GPS", "/airports/nearby?radius=50&latitude=<value>&longitude=<prop:Longitude>", "airports[] : name -> Airport | IATA Code=code_iata | City=city | Latitude=latitude | Longitude=longitude"),
        rest("Nearby airports", "Location", "/airports/nearby?radius=50&latitude=<prop:Latitude>&longitude=<prop:Longitude>", "airports[] : name -> Airport | IATA Code=code_iata | City=city | Latitude=latitude | Longitude=longitude"),
    ],
    ..Provider::NEW
};

const SCAMADVISER: Provider = Provider {
    id: "scamadviser",
    name: "ScamAdviser",
    about: "Trust scores for websites.",
    site: "https://www.scamadviser.com/scamadviser-api",
    base: "https://api.scamadviser.cloud/v2",
    query: "apikey=<key:api_key>",
    keys: &[key("api_key", "API key")],
    gadgets: &[rest("Trust score", "Domain Website", "/trust/single?domain=<value|domain>", ". : domain -> @self | Trust Score=score | Last Checked=last_updated ; signals[] : name -> Tag | Notes=description")],
    ..Provider::NEW
};

const OB_COMPANY: &str = "Data[] : NAME -> Company | Country=COUNTRY | BvD ID=BVD_ID_NUMBER | City=CITY | Status=STATUS | Industry=NACE2_CORE_LABEL";
const OB_PERSON: &str = "Data[] : CONTACTS_HEADER_FullName -> Person | Date of Birth=CONTACTS_HEADER_Birthdate | Nationality=CONTACTS_HEADER_MultipleNationalitiesLabel | Contact ID=CONTACTS_HEADER_IdDirector";
macro_rules! orbis {
    (companies $where:literal) => {
        concat!("POST /Companies/data << {\"WHERE\":[", $where, "],\"SELECT\":[\"NAME\",\"BVD_ID_NUMBER\",\"COUNTRY\",\"CITY\",\"STATUS\",\"NACE2_CORE_LABEL\"]}")
    };
    (people $where:literal) => {
        concat!("POST /Contacts/data << {\"WHERE\":[", $where, "],\"SELECT\":[\"CONTACTS_HEADER_FullName\",\"CONTACTS_HEADER_IdDirector\",\"CONTACTS_HEADER_Birthdate\",\"CONTACTS_HEADER_MultipleNationalitiesLabel\"]}")
    };
}
const ORBIS: Provider = Provider {
    id: "orbis",
    name: "Moody's Orbis",
    about: "Companies worldwide, their owners and directors. Find the company first: the other rows use its BvD ID.",
    site: "https://www.moodys.com/web/en/us/capabilities/company-reference-data/orbis.html",
    base: "https://api.bvdinfo.com/v1/orbis",
    headers: &[("ApiToken", "<key:token>")],
    keys: &[key("token", "API token")],
    gadgets: &[
        rest("Find companies", "Organization Phrase", orbis!(companies r#"{"CompanyName":{"Text":"<value>"}}"#), OB_COMPANY),
        rest("Companies with this website", "Domain", orbis!(companies r#"{"WebsiteAddress":["<value|domain>"]}"#), OB_COMPANY),
        rest("Companies with this number", "PhoneNumber", orbis!(companies r#"{"Phone":["<value>"]}"#), OB_COMPANY),
        rest("Company profile", "Organization", r#"POST /Companies/data << {"WHERE":[{"BvDID":["<prop:BvD ID>"]}],"SELECT":["NAME","ADDRESS_LINE1","POSTCODE","CITY","COUNTRY","PHONE_NUMBER","WEBSITE","EMAIL","LEI","EMPL"]}"#, "Data[] : NAME -> @self | LEI=LEI | Employees=EMPL ; Data[] : '{ADDRESS_LINE1}, {POSTCODE} {CITY}' -> Location | City=CITY | Country=COUNTRY ; Data[].PHONE_NUMBER -> PhoneNumber ; Data[].WEBSITE -> Website ; Data[].EMAIL -> EmailAddress"),
        rest("Shareholders", "Organization", r#"POST /Companies/data << {"WHERE":[{"BvDID":["<prop:BvD ID>"]}],"SELECT":["NAME","SH_NAME"]}"#, "Data[].SH_NAME -> Organization | Role='Shareholder'"),
        rest("Subsidiaries", "Organization", r#"POST /Companies/data << {"WHERE":[{"BvDID":["<prop:BvD ID>"]}],"SELECT":["NAME","SUB_NAME"]}"#, "Data[].SUB_NAME -> Company | Role='Subsidiary'"),
        rest("Ultimate and beneficial owners", "Organization", r#"POST /Companies/data << {"WHERE":[{"BvDID":["<prop:BvD ID>"]}],"SELECT":["NAME","GUO_NAME","BO_NAME"]}"#, "Data[].GUO_NAME -> Organization | Role='Global ultimate owner' ; Data[].BO_NAME -> Person | Role='Beneficial owner'"),
        rest("Directors and contacts", "Organization", orbis!(people r#"{"FromCompanies":{"BvDID":["<prop:BvD ID>"]}}"#), OB_PERSON),
        rest("Find people", "Person", orbis!(people r#"{"NameDirect":["<value>"]}"#), OB_PERSON),
        rest("People with this address", "EmailAddress", orbis!(people r#"{"EmailAddress":["<value>"]}"#), OB_PERSON),
    ],
    ..Provider::NEW
};

const UB_ROLES: &str = "data.factors[type=ceo] : fullName -> Company | Role='Director' | Company Number=code | Status=companyStatus | Jurisdiction='ua' ; data.factors[type=oldCeo] : fullName -> Company | Role='Former director' | Company Number=code | Status=companyStatus | Jurisdiction='ua' ; data.factors[type=heads] : fullName -> Company | Role='Representative' | Company Number=code | Status=companyStatus | Jurisdiction='ua' ; data.factors[type=founders] : fullName -> Company | Role='Founder' | Company Number=code | Status=companyStatus | Jurisdiction='ua' ; data.factors[type=beneficiaries] : fullName -> Company | Role='Beneficial owner' | Company Number=code | Status=companyStatus | Jurisdiction='ua' ; data.factors[type=oldBeneficiaries] : fullName -> Company | Role='Former founder or owner' | Company Number=code | Status=companyStatus | Jurisdiction='ua'";
const UB_CODE: &[&str] = &["Company Number"];
const OPENDATABOT: Provider = Provider {
    id: "opendatabot",
    name: "Opendatabot",
    about: "Ukrainian state registers: companies, courts, sanctions, vehicles and declarations. Names must be in Ukrainian.",
    site: "https://opendatabot.ua/open/api",
    base: "https://opendatabot.com/api",
    query: "apiKey=<key:api_key>",
    keys: &[key("api_key", "API key")],
    gadgets: &[
        rest("Ukrainian companies with this name", "Organization Phrase", "/v3/search/companies-by-field?field=name&partial=true&limit=<limit>&q=<value>", "data.items[] : value -> Company | Company Number=code | Jurisdiction='ua'"),
        rest("Ukrainian register entry", "Company", "/v4/company/<prop:Company Number>", "companyName -> @self | Status=USR.status | Address=USR.location | Industry=USR.primaryActivity | Capital=USR.capital | Incorporated=USR.registrationDate ~date | English Name=USR.fullNameEn | Company Number=code").ask(UB_CODE),
        rest("Ukrainian directors and owners", "Company", "/v4/company/<prop:Company Number>", "USR.ceoName -> Person | Role='Director' ; USR.heads[] : name -> Person | Role=role ; USR.beneficiaries[] : name -> Person | Role=role | Location=location | Share=amountPercent").ask(UB_CODE),
        rest("Ukrainian contact details", "Company", "/v4/company/<prop:Company Number>", "USR.phones[] -> PhoneNumber | Country='Ukraine' ; USR.location -> Location ; USR.email -> EmailAddress ; USR.webPage -> URL").ask(UB_CODE),
        rest("Ukrainian sanctions on this company", "Company", "/v3/company-sanctions?searchKeys=code&limit=<limit>&searchQuery=<prop:Company Number>", "data[] : sanctionList -> Incident | Date=startDate ~date | Notes='{sanctionReason} {decree}' | Status='until {endDate}'").ask(UB_CODE),
        rest("Sanctioned companies with this name", "Organization Phrase", "/v3/company-sanctions?searchKeys=name&limit=<limit>&searchQuery=<value>", "data[] : name[0] -> Company | Country=country | Company Number=code | Notes='{sanctionList}: {sanctionReason}'"),
        rest("Ukrainian public tenders", "Company", "/v3/tender?limit=<limit>&code=<prop:Company Number>", "data.items[] : title -> Event | Date=createdAt ~date | Notes='{id}: {amount} UAH, {status}' ; data.items[].buyer[] : legalName -> Organization | Company Number=code ; data.items[].buyer[].contactName -> Person ; data.items[].buyer[].contactEmail -> EmailAddress ; data.items[].buyer[].contactPhone -> PhoneNumber").ask(UB_CODE),
        rest("Vehicles of this Ukrainian company", "Company", "/v3/registered-cars/<prop:Company Number>", "data.items[] : '{brand} {model} {makeYear}' -> Car | Make=brand | Model=model | Notes='{color}, registered {dreg}'").ask(UB_CODE),
        rest("Open debt cases in Ukraine", "Company", "/v2/penalties/<prop:Company Number>?limit=<limit>", "data.items[] : 'Enforcement case {number}' -> Incident | Notes='{category}, {executor}'").ask(UB_CODE),
        rest("Ukrainian court case counts", "Company", "/v2/company-courts?code=<prop:Company Number>", "data : '<value>' -> @self | Civil Cases=civil.count | Criminal Cases=criminal.count | Commercial Cases=arbitrage.count | Administrative Cases=administrative.count").ask(UB_CODE),
        rest("Companies linked to this person in Ukraine", "Person", "/v3/person?pib=<value>", UB_ROLES),
        rest("Politically exposed in Ukraine?", "Person", "/v3/pep?pib=<value>", "data.events[] : workPlace -> Organization | Role=workPost | Date=date | Company Number=workPlaceCode ; data.relatives[] : relativeName -> Person | Relation=relativeType"),
        rest("Declared officials with this name", "Person", "/v3/declarants?pib=<value>", "data.items[] : pib -> Person | Role=lastWorkPost | Employer=lastWorkPlace | Notes='Last declaration {lastDeclarationYear}' ; data.items[] : lastWorkPlace -> Organization | Role=lastWorkPost | Company Number=workPlaceCode"),
        rest("Ukrainian and allied sanctions", "Person", "/v3/person-sanctions?searchKeys=name&limit=<limit>&searchQuery=<value>", "data[] : name -> Person | Date of Birth=birthDate | Citizenship=citizenship | Notes='{sanctionList}: {sanctionReason}'"),
        rest("Wanted in Ukraine?", "Person", "/v2/wanted?limit=<limit>&pib=<value>", "data.items[] : full_name -> Person | Date of Birth=birth_date | Status=status_text | Location=lost_place | Notes='{category}, {article_crim}'"),
        rest("Accused in Ukrainian courts", "Person", "/v2/accused?limit=<limit>&pib=<value>", "data.items[] : 'Case {number}' -> Incident | Date=date ~date | Location=court_name | Notes='{article} {description}'"),
        rest("Who uses this number in Ukraine?", "PhoneNumber", "/v4/search?limit=<limit>&phone=<value>", "company.items[] : fullName -> Company | Company Number=code | Jurisdiction='ua' ; fop.items[] : fullName -> Person | Role='Sole trader' ; lawyer.items[] : fullName -> Lawyer | Notes='Registered in Ukraine'"),
        rest("Ukrainian vehicle record", "VehicleRegistration Car", "/v4/transport?number=<prop:Registration>", "'{brand} {model} {makeYear}' -> Car | Make=brand | Model=model | Registration=number | Notes='{color}, {fuel}, {kind}' ; vin -> VinNumber"),
    ],
    ..Provider::NEW
};
