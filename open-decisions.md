# Open decisions  

- Replace the installed `/opt/homebrew/bin/servox` (December 2025) by a new Homebrew release? Recommended: yes, from the `production` build; `release.sh` currently packs the `release` build.  
- Delete `/opt/other/servox/target` (2.5 GB)? Recommended: yes, builds go to `/Volumes/Build/target`.  
- Restore upstream's `LICENSE` and `LICENSE_WHATWG_SPECS`? Recommended: yes, the MPL requires the notice.  
