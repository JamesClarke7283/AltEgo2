//! Inline SVG icons.
//!
//! Paths sourced from Lucide (MIT, https://lucide.dev) unless otherwise
//! noted. All icons use `stroke="currentColor"` so they inherit any
//! Tailwind `text-*` class applied to the `<svg>` or its parent.
//!
//! Every icon uses `viewBox="0 0 24 24"` with explicit `width="24"` /
//! `height="24"` attributes. When an icon is nested inside another SVG
//! (as in the canvas node layer), the attributes size it correctly; when
//! it's used in HTML, Tailwind `w-*` / `h-*` classes override via CSS.

use leptos::prelude::*;

use crate::state::EntityType;

// --------------------------------------------------------------------------
// Entity icon
// --------------------------------------------------------------------------

/// Icon for an entity type. The glyph itself comes from the entity table in
/// `crate::entities`.
#[component]
pub fn EntityIcon(
    entity: EntityType,
    #[prop(into, optional)] class: String,
) -> impl IntoView {
    view! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"
            width="24" height="24" fill="none"
            stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"
            class=class inner_html=entity.glyph()>
        </svg>
    }
}

// --------------------------------------------------------------------------
// UI chrome icons
// --------------------------------------------------------------------------

#[component]
pub fn IconPlus(#[prop(into, optional)] class: String) -> impl IntoView {
    view! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"
            width="24" height="24" fill="none"
            stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"
            class=class>
            <path d="M5 12h14"/><path d="M12 5v14"/>
        </svg>
    }
}

#[component]
pub fn IconMinus(#[prop(into, optional)] class: String) -> impl IntoView {
    view! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"
            width="24" height="24" fill="none"
            stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"
            class=class>
            <path d="M5 12h14"/>
        </svg>
    }
}

#[component]
pub fn IconMaximizeBox(#[prop(into, optional)] class: String) -> impl IntoView {
    // Lucide `maximize`, used for the Fit-to-view button.
    view! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"
            width="24" height="24" fill="none"
            stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"
            class=class>
            <path d="M8 3H5a2 2 0 0 0-2 2v3"/>
            <path d="M21 8V5a2 2 0 0 0-2-2h-3"/>
            <path d="M3 16v3a2 2 0 0 0 2 2h3"/>
            <path d="M16 21h3a2 2 0 0 0 2-2v-3"/>
        </svg>
    }
}

#[component]
pub fn IconLock(#[prop(into, optional)] class: String) -> impl IntoView {
    view! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"
            width="24" height="24" fill="none"
            stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"
            class=class>
            <rect width="18" height="11" x="3" y="11" rx="2" ry="2"/>
            <path d="M7 11V7a5 5 0 0 1 10 0v4"/>
        </svg>
    }
}

#[component]
pub fn IconLockOpen(#[prop(into, optional)] class: String) -> impl IntoView {
    view! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"
            width="24" height="24" fill="none"
            stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"
            class=class>
            <rect width="18" height="11" x="3" y="11" rx="2" ry="2"/>
            <path d="M7 11V7a5 5 0 0 1 9.9-1"/>
        </svg>
    }
}

#[component]
pub fn IconSunburst(#[prop(into, optional)] class: String) -> impl IntoView {
    // The orange spiky "brand" glyph.
    view! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"
            width="24" height="24" fill="none"
            stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"
            class=class>
            <circle cx="12" cy="12" r="3.5" fill="currentColor" stroke="none"/>
            <path d="M12 2v3"/><path d="M12 19v3"/>
            <path d="M2 12h3"/><path d="M19 12h3"/>
            <path d="M4.93 4.93 7.05 7.05"/>
            <path d="m16.95 16.95 2.12 2.12"/>
            <path d="M4.93 19.07 7.05 16.95"/>
            <path d="m16.95 7.05 2.12-2.12"/>
        </svg>
    }
}

#[component]
pub fn IconSpiderWeb(#[prop(into, optional)] class: String) -> impl IntoView {
    // Hand-rolled spider-web for the empty canvas state.
    view! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100"
            width="100" height="100" fill="none"
            stroke="currentColor" stroke-width="1" stroke-linecap="round" stroke-linejoin="round"
            class=class>
            <circle cx="50" cy="50" r="42" stroke-dasharray="3 3"/>
            <circle cx="50" cy="50" r="30"/>
            <circle cx="50" cy="50" r="18"/>
            <circle cx="50" cy="50" r="8"/>
            <path d="M50 8 V92"/>
            <path d="M8 50 H92"/>
            <path d="M20 20 L80 80"/>
            <path d="M80 20 L20 80"/>
        </svg>
    }
}

#[component]
pub fn IconWinMinimize(#[prop(into, optional)] class: String) -> impl IntoView {
    view! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"
            width="24" height="24" fill="none"
            stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"
            class=class>
            <path d="M5 12h14"/>
        </svg>
    }
}

#[component]
pub fn IconWinMaximize(#[prop(into, optional)] class: String) -> impl IntoView {
    view! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"
            width="24" height="24" fill="none"
            stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"
            class=class>
            <rect x="5" y="5" width="14" height="14" rx="1"/>
        </svg>
    }
}

#[component]
pub fn IconWinClose(#[prop(into, optional)] class: String) -> impl IntoView {
    view! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"
            width="24" height="24" fill="none"
            stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"
            class=class>
            <path d="M18 6 6 18"/><path d="m6 6 12 12"/>
        </svg>
    }
}

#[component]
pub fn IconCheck(#[prop(into, optional)] class: String) -> impl IntoView {
    view! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"
            width="24" height="24" fill="none"
            stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"
            class=class>
            <path d="M20 6 9 17l-5-5"/>
        </svg>
    }
}

#[component]
pub fn IconSearch(#[prop(into, optional)] class: String) -> impl IntoView {
    // Lucide `search`.
    view! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"
            width="24" height="24" fill="none"
            stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"
            class=class>
            <circle cx="11" cy="11" r="8"/>
            <path d="m21 21-4.3-4.3"/>
        </svg>
    }
}

#[component]
pub fn IconChevronRight(#[prop(into, optional)] class: String) -> impl IntoView {
    view! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"
            width="24" height="24" fill="none"
            stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"
            class=class>
            <path d="m9 18 6-6-6-6"/>
        </svg>
    }
}

#[component]
pub fn IconSettings(#[prop(into, optional)] class: String) -> impl IntoView {
    // Lucide `settings`.
    view! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"
            width="24" height="24" fill="none"
            stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"
            class=class>
            <path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z"/>
            <circle cx="12" cy="12" r="3"/>
        </svg>
    }
}

#[component]
pub fn IconExternalLink(#[prop(into, optional)] class: String) -> impl IntoView {
    // Lucide `external-link`.
    view! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"
            width="24" height="24" fill="none"
            stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"
            class=class>
            <path d="M15 3h6v6"/>
            <path d="M10 14 21 3"/>
            <path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"/>
        </svg>
    }
}

#[component]
pub fn IconSpinner(#[prop(into, optional)] class: String) -> impl IntoView {
    // Lucide `loader-circle`.
    view! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"
            width="24" height="24" fill="none"
            stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"
            class=class>
            <path d="M21 12a9 9 0 1 1-6.219-8.56"/>
        </svg>
    }
}
