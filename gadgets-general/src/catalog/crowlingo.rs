//! Crowlingo: one key for the public side of many social networks.
//!
//! Its answers are a page with `items` for some lookups and may be a bare list
//! for others, so [`list`] accepts both. `format=clean` keeps the fields each
//! network has instead of folding them into one common record.

use crate::model::*;

/// One rule for the elements of a page or of a bare list.
macro_rules! list {
    ($($rule:literal),+) => {
        concat!($("items[] : ", $rule, " ; [] : ", $rule),+)
    };
    ($a:literal ; $b:literal) => {
        concat!("items[] : ", $a, " ; [] : ", $a, " ; items[] : ", $b, " ; [] : ", $b)
    };
}

macro_rules! post {
    ($path:literal, $body:literal) => {
        concat!("POST ", $path, "?format=clean&pagination=page << ", $body)
    };
}

const FB: &str = list!("name -> AffiliationFacebook | Username=username | Profile URL=url | User ID=id | Notes=description");
const FB_POSTS: &str = list!(
    "url -> URL | Title=text | Notes='{author.name} {date}'" ; "author.name -> AffiliationFacebook | Username=author.username | Profile URL=author.url | User ID=author.id"
);
const FB_GROUPS: &str = list!("name -> OnlineGroup | Platform='Facebook' | URL=url | Group ID=id | Notes=description");
const FB_PHOTOS: &str = list!("url -> Image | URL=image.url | Notes='{name} {description}'");
const IG: &str = list!("username -> AffiliationInstagram | Username=username | Profile URL=url | User ID=id | Notes='{name} {description}'");
const IG_POSTS: &str = list!(
    "url -> URL | Title=text | Notes='{author.username} {date}'" ; "location.name -> Location | Location ID=location.id | Source='Instagram post'"
);
const IG_AUTHORS: &str = list!(
    "url -> URL | Title=text | Notes='{author.username} {date}'" ; "author.username -> AffiliationInstagram | Username=author.username | Profile URL=author.url | User ID=author.id"
);
const TW: &str = list!("name -> AffiliationTwitter | Username=screen_name | Profile URL=url | Notes=description");
const TWEETS: &str = list!(
    "text -> Twit | Handle=author.screen_name | URL=url | Date=date" ; "author.name -> AffiliationTwitter | Username=author.screen_name | Profile URL=author.url | Notes=author.description"
);
const TT: &str = list!("username -> AffiliationTikTok | Username=username | Profile URL=url | User ID=id | Notes='{nickname} {signature}'");
const TT_POSTS: &str = list!(
    "url -> URL | Title=description | Notes='{author.username} {date}'" ; "author.username -> AffiliationTikTok | Username=author.username | Profile URL=author.url | User ID=author.id"
);
const VK: &str = list!("title -> AffiliationVKontakte | Username=username | Profile URL=url | User ID=id");
const OK: &str = list!("'{first_name} {last_name}' -> AffiliationOK | Profile URL=url | User ID=id | Notes='{age} {city}'");
const LI: &str = list!("title -> AffiliationLinkedIn | Username=url ~handle | Profile URL=url | Notes='{description} {summary}'");
const LI_POSTS: &str = list!("url -> URL | Title=text | Notes='{author.name} {date}'");
const BSKY: &str = list!("username -> Affiliation | Network='Bluesky' | Username=username | Profile URL=url | Notes='{title} {description}'");
const WEIBO: &str = list!("username -> AffiliationWeibo | Profile URL=url | User ID=id | Notes=description");
const NEWS: &str = list!("url -> URL | Title=title | Notes='{domain} {date}'");

pub const CROWLINGO: Provider = Provider {
    id: "crowlingo",
    name: "Crowlingo",
    about: "Public profiles, posts and groups on Facebook, Instagram, LinkedIn, X, TikTok, VK, OK, Weibo, Snapchat, WhatsApp and Bluesky. Paid.",
    site: "https://media.crowlingo.com/signup",
    base: "https://api.crowlingo.com",
    headers: &[("x-api-key", "<key:api_key>")],
    keys: &[key("api_key", "API key")],
    gadgets: &[
        // ---- Facebook ----
        rest("Facebook profiles matching this", "Person Alias Phrase", post!("/facebook/search/users", r#"{"query":"<value>"}"#), FB),
        rest("Facebook pages matching this", "Organization Phrase Person", post!("/facebook/search/pages", r#"{"query":"<value>"}"#), FB),
        rest("Facebook groups matching this", "Phrase Organization Location", post!("/facebook/search/groups", r#"{"query":"<value>"}"#), FB_GROUPS),
        rest("Facebook posts mentioning this", "Phrase Person Organization Hashtag", post!("/facebook/search/posts", r#"{"query":"<value>"}"#), FB_POSTS),
        rest("Facebook photos matching this", "Phrase Person Location", post!("/facebook/search/photos", r#"{"query":"<value>"}"#), FB_PHOTOS),
        rest("Facebook places matching this", "Location Phrase", post!("/facebook/search/places", r#"{"query":"<value>"}"#), list!("name -> Location | Facebook URL=url | Notes=description")),
        rest("Facebook events matching this", "Phrase Location Organization", post!("/facebook/search/events", r#"{"query":"<value>"}"#), list!("name -> Event | URL=url | Notes='{description} {sub_description}'")),
        rest("Facebook profile", "AffiliationFacebook", post!("/facebook/users/info", r#"{"user_id":"<prop:Username|handle>"}"#), "name -> @self | User ID=id | Profile URL=url | Other Name=alternate_name | About=bio | Gender=gender | Followers=stats.followers | Following=stats.following | Verified=is_verified ; . : name -> Person | Gender=gender ; image -> Image | URL=image ; photos[] : url -> Image | URL=url"),
        rest("Facebook posts", "AffiliationFacebook", post!("/facebook/users/posts", r#"{"user_id":"<prop:Username|handle>"}"#), list!("url -> URL | Title=text | Notes=date")),
        rest("Facebook friends", "AffiliationFacebook", post!("/facebook/users/friends", r#"{"user_id":"<prop:Username|handle>"}"#), list!("name -> AffiliationFacebook | Profile URL=url | User ID=id | Notes=description")),
        rest("Facebook photos", "AffiliationFacebook", post!("/facebook/users/photos", r#"{"user_id":"<prop:Username|handle>"}"#), FB_PHOTOS),
        rest("Facebook likes", "AffiliationFacebook", post!("/facebook/users/likes", r#"{"user_id":"<prop:Username|handle>"}"#), list!("name -> FacebookObject | URL=url | Object ID=id | Type=type | Notes=description")),
        rest("Facebook posts mentioning this account", "AffiliationFacebook", post!("/facebook/users/mentions", r#"{"user_id":"<prop:Username|handle>"}"#), FB_POSTS),
        rest("Facebook group posts", "OnlineGroup", post!("/facebook/groups/posts", r#"{"group_id":"<prop:Group ID>"}"#), FB_POSTS).ask(&["Group ID"]),
        rest("Comments on this Facebook post", "FacebookObject", post!("/facebook/posts/comments", r#"{"post_id":"<prop:Object ID>"}"#), list!("text -> Phrase | Source=url | Notes='{author.name} {date}'" ; "author.name -> AffiliationFacebook | Username=author.username | Profile URL=author.url | User ID=author.id")).ask(&["Object ID"]),
        rest("Facebook posts with this hashtag", "Hashtag", post!("/facebook/hashtags/posts", r#"{"hashtag":"<value|tail>"}"#), FB_POSTS),
        // ---- Instagram ----
        rest("Instagram accounts matching this", "Person Alias Phrase Organization", post!("/instagram/search/users", r#"{"query":"<value>"}"#), IG),
        rest("Instagram profile", "AffiliationInstagram Alias", post!("/instagram/users/info", r#"{"username":"<prop:Username|handle>"}"#), "username -> @self | User ID=id | Profile URL=url | Full Name=name | About=description | Private=private | Verified=verified | Category=category | Followers=stats.followers | Following=stats.following | Posts=stats.posts ; website -> URL ; links[] : url -> URL | Title=title ; name -> Person ; image -> Image | URL=image"),
        rest("Instagram posts", "AffiliationInstagram", post!("/instagram/users/feed", r#"{"username":"<prop:Username|handle>"}"#), IG_POSTS),
        rest("Instagram followers", "AffiliationInstagram", post!("/instagram/users/followers", r#"{"user_id":"<prop:User ID>"}"#), IG).ask(&["User ID"]),
        rest("Instagram following", "AffiliationInstagram", post!("/instagram/users/following", r#"{"user_id":"<prop:User ID>"}"#), IG).ask(&["User ID"]),
        rest("Instagram posts with this hashtag", "Hashtag", post!("/instagram/hashtags/feed", r#"{"tag_name":"<value|tail>"}"#), IG_AUTHORS),
        rest("Instagram places near here", "GPS", post!("/instagram/search/locations", r#"{"latitude":"<value>","longitude":"<prop:Longitude>"}"#), list!("name -> Location | Location ID=id | Latitude=geo.latitude | Longitude=geo.longitude | Address=geo.address | Notes=category" ; "phone -> PhoneNumber | Source=name")),
        rest("Instagram posts at this place", "Location", post!("/instagram/locations/feed", r#"{"location_id":"<prop:Location ID>"}"#), IG_AUTHORS).ask(&["Location ID"]),
        rest("Comments on this Instagram post", "URL", post!("/instagram/posts/comments", r#"{"post_id":"<prop:Post ID>"}"#), list!("text -> Phrase | Notes='{author.username} {date}'" ; "author.username -> AffiliationInstagram | Username=author.username | Profile URL=author.url | User ID=author.id")).ask(&["Post ID"]),
        // ---- LinkedIn ----
        rest("LinkedIn profiles matching this", "Person Phrase", post!("/linkedin/search/users", r#"{"query":"<value>"}"#), LI),
        rest("LinkedIn companies matching this", "Organization Phrase", post!("/linkedin/search/companies", r#"{"query":"<value>"}"#), list!("title -> Company | LinkedIn URL=url | LinkedIn Name=username | Notes='{description} {subtitle}'")),
        rest("LinkedIn posts mentioning this", "Phrase Person Organization", post!("/linkedin/search/posts", r#"{"query":"<value>"}"#), LI_POSTS),
        rest("LinkedIn profile", "AffiliationLinkedIn", post!("/linkedin/users/info", r#"{"username":"<prop:Username|handle>"}"#), "username -> @self | User ID=id | First Name=first_name | Last Name=last_name | Headline=headline | Country=geolocation.country | Location=geolocation.title | Birthday=birthdate ; '{first_name} {last_name}' -> Person | Notes=headline ; geolocation.title -> Location ; image -> Image | URL=image"),
        rest("LinkedIn contact details", "AffiliationLinkedIn", post!("/linkedin/users/contact", r#"{"username":"<prop:Username|handle>"}"#), "email -> EmailAddress ; phone_numbers[] -> PhoneNumber ; websites[] -> URL ; twitter[] -> AffiliationTwitter ; address -> Location"),
        rest("LinkedIn work history", "AffiliationLinkedIn", post!("/linkedin/users/experience", r#"{"user_id":"<prop:User ID>"}"#), "subparts[] : title -> Company | Notes='{subtitle} {description}' | LinkedIn URL=url").ask(&["User ID"]),
        rest("LinkedIn education", "AffiliationLinkedIn", post!("/linkedin/users/education", r#"{"user_id":"<prop:User ID>"}"#), "subparts[] : title -> EducationInstitution | Notes='{subtitle} {description}' | LinkedIn URL=url").ask(&["User ID"]),
        rest("LinkedIn posts", "AffiliationLinkedIn", post!("/linkedin/users/posts", r#"{"user_id":"<prop:User ID>"}"#), LI_POSTS).ask(&["User ID"]),
        rest("LinkedIn company page", "Organization", post!("/linkedin/companies/info", r#"{"company_username":"<prop:LinkedIn Name>"}"#), "name -> @self | Tagline=tagline | Industry=industry_name | Type=company_type_name | Employees From=employees_count_range.start | Employees To=employees_count_range.end | About=description ; website_url -> URL ; phone -> PhoneNumber ; '{headquarter.line1} {headquarter.city} {headquarter.postal_code} {headquarter.country}' -> Location | City=headquarter.city | Country=headquarter.country ; specialities[] -> Tag ; similar_organizations[] : name -> Company | LinkedIn Name=username | Industry=industry_name | Notes='Similar company'").ask(&["LinkedIn Name"]),
        // ---- X ----
        rest("X accounts matching this", "Person Alias Phrase Organization", post!("/twitter/search/users", r#"{"query":"<value>"}"#), TW),
        rest("X posts mentioning this", "Phrase Person Organization Domain Hashtag", post!("/twitter/search/tweets", r#"{"query":"<value>"}"#), TWEETS),
        rest("X profile", "AffiliationTwitter Alias", post!("/twitter/users/user_by_screen_name", r#"{"screen_name":"<prop:Username|handle>"}"#), "name -> @self | Username=screen_name | About=description | Joined=date | Location=geolocation | Language=language | Verified=verified | Followers=followers_count | Following=friends_count | Posts=statuses_count ; website -> URL ; geolocation -> Location ; image -> Image | URL=image"),
        rest("X account origin", "AffiliationTwitter Alias", post!("/twitter/users/about", r#"{"screen_name":"<prop:Username|handle>"}"#), "username -> @self | Based In=account_based_in | Country=country | Source=location_source | Email Verified=email_verified | Phone Verified=has_verified_phone | Name Changes=username_change_count | Last Name Change=username_last_change_date ; username_history[] -> Alias | Platform='X' ; account_based_in -> Location"),
        rest("X posts", "AffiliationTwitter", post!("/twitter/users/tweets", r#"{"user_id":"<prop:Username|handle>","count":20}"#), TWEETS),
        rest("X replies", "AffiliationTwitter", post!("/twitter/users/replies", r#"{"user_id":"<prop:Username|handle>","count":20}"#), TWEETS),
        rest("X followers", "AffiliationTwitter", post!("/twitter/users/followers", r#"{"user_id":"<prop:Username|handle>","count":20}"#), TW),
        rest("X following", "AffiliationTwitter", post!("/twitter/users/following", r#"{"user_id":"<prop:Username|handle>","count":20}"#), TW),
        // ---- TikTok ----
        rest("TikTok accounts matching this", "Person Alias Phrase", post!("/tiktok/search/users", r#"{"query":"<value>"}"#), TT),
        rest("TikTok videos matching this", "Phrase Person Hashtag Organization", post!("/tiktok/search/posts", r#"{"query":"<value>"}"#), TT_POSTS),
        rest("TikTok user ID", "AffiliationTikTok Alias", post!("/tiktok/users/username", r#"{"username":"<prop:Username|handle>"}"#), "id -> @self | TikTok ID=id"),
        // ---- VK and OK ----
        rest("VK profiles matching this", "Person Phrase", post!("/vkontakte/search/people", r#"{"query":"<value>"}"#), VK),
        rest("VK communities matching this", "Phrase Organization", post!("/vkontakte/search/communities", r#"{"query":"<value>"}"#), list!("title -> OnlineGroup | Platform='VK' | URL=url | Group ID=id")),
        rest("VK profile", "AffiliationVKontakte", post!("/vkontakte/users/details", r#"{"user_ids":"<prop:User ID>"}"#), concat!("url -> @self | Username=username | Birthday=birthdate | City=city_title | Home Town=home_town | Status=status | Followers=followers_count | Last Seen=last_seen_date ; '{first_name} {last_name}' -> Person ; mobile_phone -> PhoneNumber ; home_phone -> PhoneNumber ; website -> URL ; city_title -> Location | Country=country_title ; ", list!("'{first_name} {last_name}' -> Person" ; "mobile_phone -> PhoneNumber"))).ask(&["User ID"]),
        rest("VK posts", "AffiliationVKontakte", post!("/vkontakte/users/posts", r#"{"owner_id":"<prop:User ID>"}"#), list!("url -> URL | Title=text")).ask(&["User ID"]),
        rest("VK followers", "AffiliationVKontakte", post!("/vkontakte/users/followers", r#"{"user_id":"<prop:User ID>"}"#), list!("'{first_name} {last_name}' -> AffiliationVKontakte | Username=username | Profile URL=url | User ID=id | Notes=city_title")).ask(&["User ID"]),
        rest("OK profiles matching this", "Person Phrase", post!("/okru/search/users", r#"{"query":"<value>"}"#), OK),
        rest("OK groups matching this", "Phrase Organization", post!("/okru/search/groups", r#"{"query":"<value>"}"#), list!("title -> OnlineGroup | Platform='OK' | URL=url | Group ID=id | Members=members | Notes=description")),
        rest("OK group members", "OnlineGroup", post!("/okru/groups/members", r#"{"group_id":"<prop:Group ID>"}"#), list!("title -> AffiliationOK | Username=username | Profile URL=url")).ask(&["Group ID"]),
        // ---- Snapchat, Weibo, WhatsApp, Bluesky, Dailymotion ----
        rest("Snapchat accounts matching this", "Person Alias Phrase Organization", post!("/snapchat/explore/users", r#"{"query":"<value>"}"#), "username -> AffiliationSnapchat | Username=username | Notes='{name} {description}' ; email -> EmailAddress ; phone_number -> PhoneNumber ; items[] : username -> AffiliationSnapchat | Username=username | Notes='{name} {description}' ; items[].email -> EmailAddress ; items[].phone_number -> PhoneNumber"),
        rest("Snapchat profile", "AffiliationSnapchat Alias", post!("/snapchat/<prop:Username|handle>/info", r#"{"username":"<prop:Username|handle>"}"#), "username -> @self | Full Name=name | About=description | Subscribers=subscriber_count | Address=address ; name -> Person ; website_url -> URL ; address -> Location ; image -> Image | URL=image"),
        rest("Weibo accounts matching this", "Person Alias Phrase", "POST /weibo/search/users?format=clean&pagination=page&query=<value>", WEIBO),
        rest("Weibo posts mentioning this", "Phrase Person Organization", "POST /weibo/search/posts?format=clean&pagination=page&query=<value>", list!("url -> URL | Title=text | Notes='{user.username} {date}'" ; "user.username -> AffiliationWeibo | Profile URL=user.url | User ID=user.id | Notes=user.description")),
        rest("Weibo profile", "AffiliationWeibo", "POST /weibo/user/<prop:User ID>/info?format=clean", "username -> @self | About=description | Gender=gender | Verified=verified | Verified As=verified_reason | Followers=stats.followers | Posts=stats.posts ; avatar -> Image | URL=avatar").ask(&["User ID"]),
        rest("Weibo posts", "AffiliationWeibo", "POST /weibo/user/<prop:User ID>/posts?format=clean&pagination=page", list!("url -> URL | Title=text | Notes=date")).ask(&["User ID"]),
        rest("WhatsApp channels matching this", "Phrase Organization Person", post!("/whatsapp/channels/search", r#"{"query":"<value>"}"#), "name -> OnlineGroup | Platform='WhatsApp' | Group ID=id | Members=stats.members | Notes=description ; items[] : name -> OnlineGroup | Platform='WhatsApp' | Group ID=id | Members=stats.members | Notes=description ; [] : name -> OnlineGroup | Platform='WhatsApp' | Group ID=id | Members=stats.members | Notes=description"),
        rest("WhatsApp group details", "OnlineGroup", post!("/whatsapp/groups/info", r#"{"group_id":"<prop:Group ID>"}"#), "id -> @self | Name=name | About=description | Created=date ~date | Members=stats.members | Admins=stats.admins ; members[] : id -> PhoneNumber | Name=name | Admin=admin ; author.id -> PhoneNumber | Notes='Group creator'").ask(&["Group ID"]),
        rest("Telegram channels about this", "Phrase", post!("/telemetrio/search/channels", r#"{"query":"<value>"}"#), list!("title -> AffiliationTelegram | Members=members_count | Country=country | Notes=category")),
        rest("Bluesky accounts matching this", "Person Alias Phrase", post!("/bluesky/users/search", r#"{"query":"<value>"}"#), BSKY),
        rest("Dailymotion videos", "Alias", post!("/dailymotion/users/videos", r#"{"user_id":"<value|handle>"}"#), list!("url -> URL | Title=title | Notes='{owner_screenname} {date}'")),
        // ---- Text search across sites ----
        rest("News articles about this", "Phrase Person Organization Domain", post!("/gdelt/search/articles", r#"{"query":"<value>"}"#), NEWS),
        rest("Forum posts about this", "Phrase Person Alias Domain", post!("/boardreader/search", r#"{"query":"<value>"}"#), list!("url -> URL | Title=subject | Notes='{site.domain} {date}'" ; "author.pseudo -> Alias | Platform=site.domain | Profile URL=author.url")),
        rest("Baidu results for this", "Phrase Person Organization Domain", post!("/baidu/search", r#"{"query":"<value>"}"#), list!("url -> URL | Title=title | Notes=description")),
    ],
    ..Provider::NEW
};
