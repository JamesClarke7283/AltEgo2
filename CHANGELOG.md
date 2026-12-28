# Changelog

Versions follow the rules in [AGENTS.md](AGENTS.md). GitLab copies the section
for a tag into that release's notes.

## 0.3.0 - 2026-12-28

### Added

- An MCP server, so that AI apps on your computer, such as Claude Code, can read
  the open graph, change it and run gadgets. Turn it on in Settings, in the new
  MCP server tab. It is off by default, only reachable from your own computer
  and needs an access token.
- A Wappalyzer gadget that shows which technologies a website uses, with
  versions where the site reveals them. It knows about 6,800 technologies and
  needs no key.
- Links with a label now show it on the graph.

### Changed

- A new app icon, the orange sunburst from the title bar, replaces the default
  Tauri logo.
- The Wappalyzer gadget replaces "Technologies in the page source", which knew
  18 technologies.

### Known limits

- Wappalyzer reads a page without running it, so it misses technologies that
  only show up as JavaScript variables in a browser.

## 0.2.0 - 2026-12-28

### Added

- 204 entity types in 14 collapsible palette categories, matching the types in
  Maltego Community Edition. Graphs saved with 0.1.0 still open.
- 1,419 gadgets from 136 sources, covering social media, web search, DNS and
  networks, threat intelligence, companies, people and files. Right-click a node
  to see the gadgets for its type, or search the menu by name.
- Settings, behind the cog in the title bar, for the API keys some gadgets need.
  Keys are saved unencrypted on your computer and are sent only to the service
  they belong to.
- Web search with DuckDuckGo, which needs no key, or Brave Search with an API key.
- A gadget that runs transforms from any server using Maltego's open protocol,
  such as a `maltego-trx` project.
- A loading screen while a gadget runs.

### Changed

- Check Username checks the 3,000 best-known sites first and stops there. The
  full list has grown to about 30,000, mostly small forums.

### Fixed

- Check Username no longer fails with "Too many open files" on a second run.
- Check Username reports fewer false matches, and it can now check sites whose
  address is built from a forum template.

### Known limits

- Most sources that need a paid key have not been tested with a real one.
- 13 Maltego sources are not included, because their API is private,
  undocumented or gone: Constella, District 4, Epieos, PeopleMon, WEB-IQ,
  Gradient, Elemendar, Polonious, EntitiesUA, Maltego Evidence, ThreatCrowd,
  Hades and LoginsoftOSINT.
- ThreatMiner gadgets are included, but the service was down when last checked.

## 0.1.0 - 2026-12-14

First release: a graph editor with file dialogs, undo and keyboard shortcuts,
the Check Username gadget, and installers for Windows, Linux and macOS on Apple
silicon.
