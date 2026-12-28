//! Social networks and the accounts on them.

use crate::model::*;

pub const PROVIDERS: &[&Provider] =
    &[&PROFILES, &GITHUB, &REDDIT, &TELEGRAM, &YOUTUBE, &X, &FACEBOOK, &INSTAGRAM, &super::crowlingo::CROWLINGO, &TWITCH, &DISCORD, &VK, &FLICKR, &BLUESKY, &MASTODON, &TIKTOK, &GRAVATAR, &KEYBASE, &STACK, &HACKERNEWS];

/// Works on every affiliation, whatever the network.
const PROFILES: Provider = Provider {
    id: "profile",
    name: "Profile",
    about: "Reads the account's public page and moves between names, aliases and links.",
    site: "https://git.novora.ai/novora/AltEgo2",
    gadgets: &[
        native("Alias", "Affiliation", "text:account_alias"),
        native("Person", "Affiliation", "text:account_person"),
        native("Profile page", "Affiliation", "text:account_url"),
        native("Public profile details", "Affiliation", "profile").direct(),
        native("Links and contacts on this node", "Affiliation", "props:urls"),
    ],
    ..Provider::NEW
};

const GITHUB: Provider = Provider {
    id: "github",
    name: "GitHub",
    about: "Accounts, organizations and code. A token raises the limit from 60 to 5,000 lookups an hour.",
    site: "https://github.com/settings/tokens",
    base: "https://api.github.com",
    headers: &[("Authorization", "Bearer <key:token>")],
    keys: &[key("token", "Access token").optional()],
    gadgets: &[
        rest("GitHub account", "Alias", "/users/<value|handle>", ". : login -> AffiliationGitHub | Username=login | Profile URL=html_url | Notes='{name} {bio}'"),
        rest(
            "Account details",
            "AffiliationGitHub",
            "/users/<prop:Username|handle>",
            ". : login -> @self | Full Name=name | Company=company | Location=location | Bio=bio | Joined=created_at | Repositories=public_repos | Followers=followers ; name -> Person ; email -> EmailAddress ; blog -> URL ; location -> Location ; company -> Company ; 'https://x.com/{twitter_username}' -> URL ; avatar_url -> Image | URL=avatar_url",
        ),
        rest("Organizations", "AffiliationGitHub", "/users/<prop:Username|handle>/orgs", "[] : login -> Organization | Notes=description"),
        rest("Repositories", "AffiliationGitHub", "/users/<prop:Username|handle>/repos?per_page=100&sort=pushed", "[] : html_url -> URL | Title=full_name | Notes=description"),
        rest("Followers", "AffiliationGitHub", "/users/<prop:Username|handle>/followers?per_page=<limit>", "[] : login -> AffiliationGitHub | Username=login | Profile URL=html_url"),
        rest("Following", "AffiliationGitHub", "/users/<prop:Username|handle>/following?per_page=<limit>", "[] : login -> AffiliationGitHub | Username=login | Profile URL=html_url"),
        rest("SSH keys", "AffiliationGitHub", "/users/<prop:Username|handle>/keys", "[] : key -> Phrase | Notes='SSH key {id}'"),
        rest("Accounts with this address", "EmailAddress", "/search/users?q=<value>+in:email", "items[] : login -> AffiliationGitHub | Username=login | Profile URL=html_url"),
        rest("Accounts with this name", "Person", "/search/users?q=fullname:<value|phrase>", "items[] : login -> AffiliationGitHub | Username=login | Profile URL=html_url"),
        rest("Commit authors using this address", "EmailAddress", "/search/commits?q=author-email:<value>", "items[] : commit.author.name -> Person ; items[] : author.login -> AffiliationGitHub | Username=author.login | Profile URL=author.html_url"),
        rest("Organization members", "Organization", "/orgs/<value>/public_members?per_page=<limit>", "[] : login -> AffiliationGitHub | Username=login | Profile URL=html_url"),
        rest("Repositories about this", "Phrase", "/search/repositories?q=<value>&per_page=<limit>", "items[] : html_url -> URL | Title=full_name | Notes=description"),
    ],
    ..Provider::NEW
};

const REDDIT: Provider = Provider {
    id: "reddit",
    name: "Reddit",
    about: "Accounts, posts and communities. Needs a free app registration.",
    site: "https://www.reddit.com/prefs/apps",
    base: "https://oauth.reddit.com",
    oauth: Some(OAuth { token_url: "https://www.reddit.com/api/v1/access_token", form: "grant_type=client_credentials" }),
    basic: Some(("<key:client_id>", "<key:client_secret>")),
    keys: &[key("client_id", "Client ID").plain(), key("client_secret", "Client secret")],
    gadgets: &[
        rest("Reddit account", "Alias", "/user/<value|handle>/about", "data : name -> AffiliationReddit | Username=name | Profile URL='https://www.reddit.com/user/{name}' | Notes=subreddit.public_description"),
        rest("Account details", "AffiliationReddit", "/user/<prop:Username|handle>/about", "data : name -> @self | Joined=created_utc ~date | Karma=total_karma | About=subreddit.public_description | Verified Email=has_verified_email"),
        rest("Posts", "AffiliationReddit", "/user/<prop:Username|handle>/submitted?limit=<limit>", "data.children[].data : 'https://www.reddit.com{permalink}' -> URL | Title=title | Notes='r/{subreddit}'"),
        rest("Comments", "AffiliationReddit", "/user/<prop:Username|handle>/comments?limit=<limit>", "data.children[].data : body -> Phrase | Source='https://www.reddit.com{permalink}' | Notes='r/{subreddit}'"),
        rest("Communities posted in", "AffiliationReddit", "/user/<prop:Username|handle>/comments?limit=100", "data.children[].data : 'r/{subreddit}' -> OnlineGroup | Platform='Reddit' | URL='https://www.reddit.com/r/{subreddit}'"),
        rest("Posts mentioning this", "Phrase Person Domain", "/search?limit=<limit>&q=<value|phrase>", "data.children[].data : 'https://www.reddit.com{permalink}' -> URL | Title=title | Notes='u/{author} in r/{subreddit}'"),
        rest("Communities about this", "Phrase", "/subreddits/search?limit=<limit>&q=<value>", "data.children[].data : display_name_prefixed -> OnlineGroup | Platform='Reddit' | Members=subscribers | URL='https://www.reddit.com{url}'"),
    ],
    ..Provider::NEW
};

const TELEGRAM: Provider = Provider {
    id: "telegram",
    name: "Telegram",
    about: "Recent posts of public channels, from the web preview.",
    site: "https://t.me/",
    gadgets: &[native("Recent channel posts", "AffiliationTelegram Alias", "telegram")],
    ..Provider::NEW
};

const YOUTUBE: Provider = Provider {
    id: "youtube",
    name: "YouTube",
    about: "Channels, videos and comments through the YouTube Data API.",
    site: "https://console.cloud.google.com/apis/library/youtube.googleapis.com",
    base: "https://www.googleapis.com/youtube/v3",
    query: "key=<key:api_key>",
    keys: &[key("api_key", "Google API key")],
    gadgets: &[
        rest("YouTube channel", "Alias", "/channels?part=snippet,statistics&forHandle=<value|handle>", "items[] : snippet.title -> AffiliationYouTube | Username=snippet.customUrl | Profile URL='https://www.youtube.com/channel/{id}' | Notes=snippet.description"),
        rest("Channel details", "AffiliationYouTube", "/channels?part=snippet,statistics&forHandle=<prop:Username|handle>", "items[] : snippet.title -> @self | Joined=snippet.publishedAt | Country=snippet.country | Subscribers=statistics.subscriberCount | Videos=statistics.videoCount | About=snippet.description"),
        rest("Channels matching this", "Phrase Person Organization", "/search?part=snippet&type=channel&maxResults=50&q=<value>", "items[] : snippet.title -> AffiliationYouTube | Profile URL='https://www.youtube.com/channel/{id.channelId}' | Notes=snippet.description"),
        rest("Videos matching this", "Phrase Person Organization", "/search?part=snippet&type=video&maxResults=50&q=<value>", "items[] : 'https://www.youtube.com/watch?v={id.videoId}' -> URL | Title=snippet.title | Notes='{snippet.channelTitle} {snippet.publishedAt}'"),
        rest("Videos filmed near here", "GPS", "/search?part=snippet&type=video&maxResults=50&locationRadius=5km&location=<value>,<prop:Longitude>", "items[] : 'https://www.youtube.com/watch?v={id.videoId}' -> URL | Title=snippet.title | Notes='{snippet.channelTitle} {snippet.publishedAt}'"),
    ],
    ..Provider::NEW
};

const X: Provider = Provider {
    id: "x",
    name: "X / Twitter",
    about: "Accounts and posts through the official X API.",
    site: "https://developer.x.com/en/portal/dashboard",
    base: "https://api.x.com/2",
    headers: &[("Authorization", "Bearer <key:bearer>")],
    keys: &[key("bearer", "Bearer token")],
    gadgets: &[
        rest("X account", "Alias", "/users/by/username/<value|handle>?user.fields=description,location,url,created_at", "data : name -> AffiliationTwitter | Username=username | Profile URL='https://x.com/{username}' | Notes=description"),
        rest("Account details", "AffiliationTwitter", "/users/by/username/<prop:Username|handle>?user.fields=description,location,url,created_at,public_metrics,verified", "data : name -> @self | Joined=created_at | Location=location | About=description | Followers=public_metrics.followers_count | Following=public_metrics.following_count | Posts=public_metrics.tweet_count ; data.location -> Location ; data.url -> URL"),
        rest("Recent posts", "AffiliationTwitter", "/tweets/search/recent?max_results=100&tweet.fields=created_at&query=from:<prop:Username|handle>", "data[] : text -> Twit | URL='https://x.com/i/status/{id}' | Date=created_at"),
        rest("Posts mentioning this", "Phrase Hashtag Domain Person", "/tweets/search/recent?max_results=100&tweet.fields=created_at&query=<value|phrase>", "data[] : text -> Twit | URL='https://x.com/i/status/{id}' | Date=created_at"),
        rest("Posts mentioning this account", "AffiliationTwitter", "/tweets/search/recent?max_results=100&tweet.fields=created_at&query=@<prop:Username|handle>", "data[] : text -> Twit | URL='https://x.com/i/status/{id}' | Date=created_at"),
    ],
    ..Provider::NEW
};

const FACEBOOK: Provider = Provider {
    id: "facebook",
    name: "Facebook",
    about: "Public Pages through Meta's Graph API. Personal profiles are not available to any API.",
    site: "https://developers.facebook.com/tools/explorer/",
    base: "https://graph.facebook.com/v23.0",
    query: "access_token=<key:token>",
    keys: &[key("token", "Graph API access token")],
    gadgets: &[
        rest("Pages matching this", "Phrase Person Organization Alias", "/pages/search?fields=id,name,location,link&q=<value>", "data[] : name -> AffiliationFacebook | Username=id | Profile URL=link | Notes='{location.city} {location.country}'"),
        rest(
            "Page details",
            "AffiliationFacebook",
            "/<prop:Username|handle>?fields=id,name,about,category,emails,fan_count,link,location,phone,website",
            ". : name -> @self | Category=category | About=about | Followers=fan_count | Page ID=id ; emails -> EmailAddress ; phone -> PhoneNumber ; website -> URL ; location : '{street} {city} {country}' -> Location | City=city | Country=country | Latitude=latitude | Longitude=longitude",
        ),
        rest("Page posts", "AffiliationFacebook", "/<prop:Username|handle>/posts?limit=<limit>&fields=message,created_time,permalink_url", "data[] : permalink_url -> URL | Title=message | Notes=created_time"),
        rest("Page events", "AffiliationFacebook", "/<prop:Username|handle>/events?limit=<limit>&fields=name,start_time,end_time,place", "data[] : name -> Event | Start=start_time | End=end_time | Location=place.name"),
        rest("Page photos", "AffiliationFacebook", "/<prop:Username|handle>/photos?type=uploaded&limit=<limit>&fields=name,link,images", "data[] : name -> Image | URL=images[0].source | Notes=link"),
        rest("Object details", "FacebookObject", "/<value>?metadata=1", ". : id -> @self | Name=name | Type=metadata.type"),
    ],
    ..Provider::NEW
};

const INSTAGRAM: Provider = Provider {
    id: "instagram",
    name: "Instagram",
    about: "Business and creator accounts through Meta's Graph API. You need your own business account to query from.",
    site: "https://developers.facebook.com/docs/instagram-platform/instagram-graph-api/reference/ig-user/business_discovery",
    base: "https://graph.facebook.com/v23.0/<key:account_id>",
    query: "access_token=<key:token>",
    keys: &[key("token", "Graph API access token"), key("account_id", "Your Instagram business account ID").plain()],
    gadgets: &[
        rest("Instagram account", "Alias", "?fields=business_discovery.username(<value|handle>)%7Busername,name,biography,website%7D", "business_discovery : name -> AffiliationInstagram | Username=username | Profile URL='https://www.instagram.com/{username}/' | Notes=biography"),
        rest("Account details", "AffiliationInstagram", "?fields=business_discovery.username(<prop:Username|handle>)%7Busername,name,biography,website,followers_count,follows_count,media_count%7D", "business_discovery : name -> @self | About=biography | Followers=followers_count | Following=follows_count | Posts=media_count ; business_discovery.website -> URL"),
        rest("Recent posts", "AffiliationInstagram", "?fields=business_discovery.username(<prop:Username|handle>)%7Bmedia.limit(<limit>)%7Bcaption,permalink,timestamp%7D%7D", "business_discovery.media.data[] : permalink -> URL | Title=caption | Notes=timestamp"),
    ],
    ..Provider::NEW
};

const TWITCH: Provider = Provider {
    id: "twitch",
    name: "Twitch",
    about: "Channels and videos. Needs a free app registration.",
    site: "https://dev.twitch.tv/console/apps",
    base: "https://api.twitch.tv/helix",
    headers: &[("Client-Id", "<key:client_id>")],
    oauth: Some(OAuth { token_url: "https://id.twitch.tv/oauth2/token", form: "client_id=<key:client_id>&client_secret=<key:client_secret>&grant_type=client_credentials" }),
    keys: &[key("client_id", "Client ID").plain(), key("client_secret", "Client secret")],
    gadgets: &[
        rest("Twitch channel", "Alias", "/users?login=<value|handle|lower>", "data[] : display_name -> AffiliationTwitch | Username=login | Profile URL='https://www.twitch.tv/{login}' | Notes=description"),
        rest("Channel details", "AffiliationTwitch", "/users?login=<prop:Username|handle|lower>", "data[] : display_name -> @self | Joined=created_at | About=description | Type=broadcaster_type | User ID=id ; data[] : display_name -> Image | URL=profile_image_url"),
        rest("Channels matching this", "Phrase Person", "/search/channels?first=<limit>&query=<value>", "data[] : display_name -> AffiliationTwitch | Username=broadcaster_login | Profile URL='https://www.twitch.tv/{broadcaster_login}' | Notes='{game_name} {title}'"),
        rest("Live now", "AffiliationTwitch", "/streams?user_login=<prop:Username|handle|lower>", "data[] : title -> Phrase | Notes='{game_name}, {viewer_count} viewers since {started_at}'"),
    ],
    ..Provider::NEW
};

const DISCORD: Provider = Provider {
    id: "discord",
    name: "Discord",
    about: "Looks up server invites. A bot token also allows user ID lookups.",
    site: "https://discord.com/developers/applications",
    base: "https://discord.com/api/v10",
    headers: &[("Authorization", "Bot <key:bot_token>")],
    keys: &[key("bot_token", "Bot token").optional()],
    gadgets: &[
        rest("Server behind this invite", "URL AffiliationDiscord Phrase", "/invites/<value|tail>?with_counts=true", ". : guild.name -> OnlineGroup | Platform='Discord' | URL='https://discord.gg/{code}' | Members=approximate_member_count | Notes=guild.description ; . : inviter.username -> AffiliationDiscord | Username=inviter.username | Notes='User ID {inviter.id}'"),
        rest("Account with this user ID", "Identifier Phrase", "/users/<value|digits>", ". : username -> AffiliationDiscord | Username=username | Notes='{global_name}, user ID {id}'"),
    ],
    ..Provider::NEW
};

const VK: Provider = Provider {
    id: "vk",
    name: "VKontakte",
    about: "People, communities and posts through the VK API.",
    site: "https://dev.vk.com/en/api/access-token/getting-started",
    base: "https://api.vk.com/method",
    query: "v=5.199&access_token=<key:token>",
    keys: &[key("token", "Access token")],
    gadgets: &[
        rest("VK account", "Alias", "/users.get?user_ids=<value|handle>&fields=screen_name,city,country,about", "response[] : '{first_name} {last_name}' -> AffiliationVKontakte | Username=screen_name | Profile URL='https://vk.com/id{id}' | Notes='{city.title} {country.title}'"),
        rest("Account details", "AffiliationVKontakte", "/users.get?user_ids=<prop:Username|handle>&fields=about,bdate,city,country,career,site,status,home_town,followers_count,contacts", "response[] : id -> @self | Date of Birth=bdate | City=city.title | Country=country.title | About=about | Status=status | Followers=followers_count ; response[] : '{first_name} {last_name}' -> Person ; response[] : '{city.title} {country.title}' -> Location ; response[].site -> URL ; response[].mobile_phone -> PhoneNumber"),
        rest("People with this name", "Person", "/users.search?count=<limit>&fields=screen_name,city,country&q=<value>", "response.items[] : '{first_name} {last_name}' -> AffiliationVKontakte | Username=screen_name | Profile URL='https://vk.com/id{id}' | Notes='{city.title} {country.title}'"),
        rest("Communities about this", "Phrase Organization", "/groups.search?count=<limit>&q=<value>", "response.items[] : name -> OnlineGroup | Platform='VKontakte' | URL='https://vk.com/{screen_name}'"),
        rest("Friends", "AffiliationVKontakte", "/friends.get?count=<limit>&fields=screen_name&user_id=<prop:Profile URL|digits>", "response.items[] : '{first_name} {last_name}' -> AffiliationVKontakte | Username=screen_name | Profile URL='https://vk.com/id{id}'"),
        rest("Wall posts", "AffiliationVKontakte", "/wall.get?count=<limit>&domain=<prop:Username|handle>", "response.items[] : 'https://vk.com/wall{owner_id}_{id}' -> URL | Title=text | Notes=date ~date"),
        rest("Posts mentioning this", "Phrase Hashtag", "/newsfeed.search?count=<limit>&q=<value>", "response.items[] : 'https://vk.com/wall{owner_id}_{id}' -> URL | Title=text | Notes=date ~date"),
    ],
    ..Provider::NEW
};

const FLICKR: Provider = Provider {
    id: "flickr",
    name: "Flickr",
    about: "Accounts and photos.",
    site: "https://www.flickr.com/services/apps/create/",
    base: "https://api.flickr.com/services/rest",
    query: "format=json&nojsoncallback=1&api_key=<key:api_key>",
    keys: &[key("api_key", "API key")],
    gadgets: &[
        rest("Flickr account with this address", "EmailAddress", "/?method=flickr.people.findByEmail&find_email=<value>", "user : username._content -> AffiliationFlickr | Username=nsid | Profile URL='https://www.flickr.com/people/{nsid}/'"),
        rest("Flickr account", "Alias", "/?method=flickr.people.findByUsername&username=<value|handle>", "user : username._content -> AffiliationFlickr | Username=nsid | Profile URL='https://www.flickr.com/people/{nsid}/'"),
        rest("Account details", "AffiliationFlickr", "/?method=flickr.people.getInfo&user_id=<prop:Username>", "person : username._content -> @self | Full Name=realname._content | Location=location._content | About=description._content | Photos=photos.count._content ; person.realname._content -> Person ; person.location._content -> Location"),
        rest("Photos", "AffiliationFlickr", "/?method=flickr.people.getPublicPhotos&extras=url_l,date_taken&per_page=<limit>&user_id=<prop:Username>", "photos.photo[] : title -> Image | URL=url_l | Notes=datetaken"),
        rest("Photos taken near here", "GPS", "/?method=flickr.photos.search&radius=5&extras=url_l,date_taken,owner_name&per_page=<limit>&lat=<value>&lon=<prop:Longitude>", "photos.photo[] : title -> Image | URL=url_l | Notes='{ownername} {datetaken}'"),
        rest("Photos about this", "Phrase Hashtag Location", "/?method=flickr.photos.search&extras=url_l,date_taken,owner_name&per_page=<limit>&text=<value>", "photos.photo[] : title -> Image | URL=url_l | Notes='{ownername} {datetaken}'"),
    ],
    ..Provider::NEW
};

const BLUESKY: Provider = Provider {
    id: "bluesky",
    name: "Bluesky",
    about: "Public profiles and posts.",
    site: "https://docs.bsky.app/",
    base: "https://public.api.bsky.app/xrpc",
    gadgets: &[
        rest("Accounts matching this", "Alias Person Organization", "/app.bsky.actor.searchActors?limit=<limit>&q=<value|handle>", "actors[] : displayName -> Affiliation | Network='Bluesky' | Username=handle | Profile URL='https://bsky.app/profile/{handle}' | Notes=description"),
        rest("Account of this domain", "Domain", "/app.bsky.actor.getProfile?actor=<value>", ". : displayName -> Affiliation | Network='Bluesky' | Username=handle | Profile URL='https://bsky.app/profile/{handle}' | Notes=description"),
    ],
    ..Provider::NEW
};

const MASTODON: Provider = Provider {
    id: "mastodon",
    name: "Mastodon",
    about: "Accounts across the fediverse, through mastodon.social.",
    site: "https://docs.joinmastodon.org/methods/search/",
    base: "https://mastodon.social/api/v2",
    gadgets: &[
        rest("Accounts matching this", "Alias Person Organization", "/search?type=accounts&limit=20&q=<value|handle>", "accounts[] : display_name -> Affiliation | Network='Mastodon' | Username=acct | Profile URL=url | Notes='Joined {created_at}'"),
        rest("Hashtags like this", "Hashtag Phrase", "/search?type=hashtags&limit=20&q=<value>", "hashtags[] : '#{name}' -> Hashtag | Platform='Mastodon' | Notes=url"),
    ],
    ..Provider::NEW
};

const TIKTOK: Provider = Provider {
    id: "tiktok",
    name: "TikTok",
    about: "Author and title of a public video.",
    site: "https://developers.tiktok.com/doc/embed-videos/",
    base: "https://www.tiktok.com",
    gadgets: &[rest("Author of this video", "URL", "/oembed?url=<value>", ". : author_name -> AffiliationTikTok | Username=author_url ~handle | Profile URL=author_url | Notes=title")],
    ..Provider::NEW
};

const GRAVATAR: Provider = Provider {
    id: "gravatar",
    name: "Gravatar",
    about: "The public profile tied to an email address. Only a hash of the address is sent.",
    site: "https://gravatar.com/developers/",
    base: "https://gravatar.com",
    gadgets: &[rest(
        "Gravatar profile",
        "EmailAddress",
        "/<value|md5>.json",
        "entry[] : displayName -> Affiliation | Network='Gravatar' | Username=preferredUsername | Profile URL=profileUrl | Notes=aboutMe ; entry[].name : formatted -> Person ; entry[].currentLocation -> Location ; entry[].accounts[] : url -> URL | Title='{name} {username}' ; entry[] : preferredUsername -> Image | URL=thumbnailUrl",
    )],
    ..Provider::NEW
};

const KEYBASE: Provider = Provider {
    id: "keybase",
    name: "Keybase",
    about: "Accounts people have proven they own.",
    site: "https://keybase.io/docs/api/1.0/call/user/lookup",
    base: "https://keybase.io/_/api/1.0",
    gadgets: &[
        rest("Proven accounts", "Alias", "/user/lookup.json?usernames=<value|handle>", "them[].proofs_summary.all[] : nametag -> Affiliation | Network=proof_type | Username=nametag | Profile URL=service_url ; them[].profile.full_name -> Person ; them[].profile.location -> Location"),
        rest("Keybase user of this X account", "AffiliationTwitter", "/user/lookup.json?twitter=<prop:Username|handle>", "them[] : basics.username -> Alias | Platform='Keybase'"),
        rest("Keybase user of this GitHub account", "AffiliationGitHub", "/user/lookup.json?github=<prop:Username|handle>", "them[] : basics.username -> Alias | Platform='Keybase'"),
        rest("Keybase user of this domain", "Domain", "/user/lookup.json?domain=<value>", "them[] : basics.username -> Alias | Platform='Keybase'"),
    ],
    ..Provider::NEW
};

const STACK: Provider = Provider {
    id: "stackexchange",
    name: "Stack Overflow",
    about: "Developer profiles.",
    site: "https://api.stackexchange.com/docs",
    base: "https://api.stackexchange.com/2.3",
    gadgets: &[rest("Accounts with this name", "Alias Person", "/users?site=stackoverflow&pagesize=<limit>&inname=<value|handle>", "items[] : display_name -> Affiliation | Network='Stack Overflow' | Username=user_id | Profile URL=link | Notes='{location} reputation {reputation}'")],
    ..Provider::NEW
};

const HACKERNEWS: Provider = Provider {
    id: "hackernews",
    name: "Hacker News",
    about: "Accounts and posts.",
    site: "https://hn.algolia.com/api",
    base: "https://hn.algolia.com/api/v1",
    gadgets: &[
        rest("Hacker News account", "Alias", "/users/<value|handle>", ". : username -> Affiliation | Network='Hacker News' | Username=username | Profile URL='https://news.ycombinator.com/user?id={username}' | Notes=about"),
        rest("Posts mentioning this", "Phrase Domain Person", "/search?hitsPerPage=<limit>&query=<value|phrase>", "hits[] : 'https://news.ycombinator.com/item?id={objectID}' -> URL | Title=title | Notes='{author} {created_at}'"),
    ],
    ..Provider::NEW
};
