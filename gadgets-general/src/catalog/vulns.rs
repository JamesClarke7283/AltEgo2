//! Vulnerability databases.

use crate::model::*;

pub const PROVIDERS: &[&Provider] = &[&NVD, &EPSS, &VULNERS];

const CVES: &str = "vulnerabilities[].cve : id -> CVE | Published=published | Severity=metrics.cvssMetricV31[0].cvssData.baseSeverity | Notes=descriptions[lang=en].value";
const CPES: &str = "products[].cpe : cpeName -> CPE | Product=titles[lang=en].title | Deprecated=deprecated | Notes=created";
const NVD: Provider = Provider {
    id: "nvd",
    name: "NIST NVD",
    about: "The US national vulnerability database. A free key raises the rate limit.",
    site: "https://nvd.nist.gov/developers/request-an-api-key",
    base: "https://services.nvd.nist.gov/rest/json",
    headers: &[("apiKey", "<key:api_key>")],
    keys: &[key("api_key", "API key").optional()],
    gadgets: &[
        rest("Vulnerability details", "CVE", "/cves/2.0?cveId=<value|upper>", "vulnerabilities[].cve : id -> @self | Severity=metrics.cvssMetricV31[0].cvssData.baseSeverity | Published=published | Modified=lastModified | Status=vulnStatus | Notes=descriptions[lang=en].value"),
        rest("CVSS scores", "CVE", "/cves/2.0?cveId=<value|upper>", "vulnerabilities[].cve.metrics[][].cvssData : baseScore -> CVSS | Vector=vectorString | Version=version | Notes=baseSeverity"),
        rest("Weaknesses (CWE)", "CVE", "/cves/2.0?cveId=<value|upper>", "vulnerabilities[].cve.weaknesses[].description[].value -> CWE"),
        rest("Affected products (CPE)", "CVE", "/cves/2.0?cveId=<value|upper>", "vulnerabilities[].cve.configurations[].nodes[].cpeMatch[] : criteria -> CPE | Notes='{versionStartIncluding} {versionEndExcluding}'"),
        rest("References", "CVE", "/cves/2.0?cveId=<value|upper>", "vulnerabilities[].cve.references[] : url -> URL | Notes=tags"),
        rest("Vulnerabilities in this product", "CPE", "/cves/2.0?cpeName=<value>&resultsPerPage=<limit>", CVES),
        rest("Vulnerabilities of this kind", "CWE", "/cves/2.0?cweId=<value|upper>&resultsPerPage=<limit>", CVES),
        rest("Matching vulnerabilities", "Phrase Service BuiltWithTechnology", "/cves/2.0?keywordSearch=<value>&resultsPerPage=<limit>", CVES),
        rest("Matching products", "Phrase Service BuiltWithTechnology", "/cpes/2.0?keywordSearch=<value>&resultsPerPage=<limit>", CPES),
        rest("Product details", "CPE", "/cpes/2.0?cpeMatchString=<value>&resultsPerPage=<limit>", "products[0].cpe : cpeName -> @self | Product=titles[lang=en].title | Deprecated=deprecated | Added=created | Links=refs[].ref"),
    ],
    ..Provider::NEW
};

const EPSS: Provider = Provider {
    id: "epss",
    name: "FIRST EPSS",
    about: "How likely a vulnerability is to be exploited in the next 30 days.",
    site: "https://www.first.org/epss/api",
    base: "https://api.first.org/data/v1",
    gadgets: &[rest("Exploit probability", "CVE", "/epss?cve=<value|upper>", "data[] : epss -> EPSS | Percentile=percentile | Date=date | Notes=cve")],
    ..Provider::NEW
};

const DOCS: &str = "data.search[]._source : title -> Phrase | Source=type | URL=href | Document ID=id | Notes=cvelist";
const VULNERS: Provider = Provider {
    id: "vulners",
    name: "Vulners",
    about: "Vulnerabilities, exploits and advisories in one index.",
    site: "https://vulners.com/userinfo",
    base: "https://vulners.com/api/v3",
    headers: &[("X-Api-Key", "<key:api_key>")],
    keys: &[key("api_key", "API key")],
    gadgets: &[
        rest("CVSS score", "CVE", r#"POST /search/id/ << {"id":"<value|upper>"}"#, "data.documents[] : cvss.score -> CVSS | Vector=cvss.vector | Notes=id"),
        rest("Exploit probability", "CVE", r#"POST /search/id/ << {"id":"<value|upper>","fields":["*"]}"#, "data.documents[].epss[] : epss -> EPSS | Percentile=percentile | Date=date"),
        rest("Documents about this", "CVE Software", r#"POST /search/lucene/ << {"query":"\"<value>\"","size":50}"#, DOCS),
        rest("Exploits for this", "CVE Phrase Service", r#"POST /search/lucene/ << {"query":"bulletinFamily:exploit AND \"<value>\"","size":50}"#, DOCS),
        rest("Known vulnerabilities", "Software Service", r#"POST /burp/softwareapi/ << {"software":"<value>","version":"<prop:Version>","type":"software"}"#, "data.search[]._source : id -> CVE | Severity=cvss.score | Published=published | Notes=title ; data.search[]._source.cvelist -> CVE").ask(&["Version"]),
        rest("Vulnerabilities in this product", "CPE", r#"POST /burp/softwareapi/ << {"software":"<value>","version":"","type":"cpe"}"#, "data.search[]._source.cvelist -> CVE"),
        rest("CVEs named in this document", "Phrase", r#"POST /search/id/ << {"id":"<prop:Document ID>"}"#, "data.documents[].cvelist -> CVE"),
        rest("Software named in this document", "Phrase", r#"POST /search/id/ << {"id":"<prop:Document ID>","fields":["*"]}"#, "data.documents[].affectedSoftware[] : name -> Software | Version=version"),
        rest("References of this document", "Phrase", r#"POST /search/id/ << {"id":"<prop:Document ID>","references":true}"#, "data.documents[].references -> URL ; data.references[][][] : title -> Phrase | Document ID=id | URL=href"),
    ],
    ..Provider::NEW
};
