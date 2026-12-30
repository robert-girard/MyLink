MyLink overview
- a person (sharer) shares a file(s) by a created link to a 3rd party (sharee)
- self-hostable
- link downloads can be passwork protected
- download once or timeout (24 hour default) then link and file gone


share a file Story
1. sharer logs in
2. drag and drop file(s) to share (upload progress shown with graphic, percent, and eta)
3. link (and optional password) provided that can be provided to sharee
4. files remain until downloaded (maybe X times) or timed out, then deleted
5. sharee goes to link, enters password if applicable, clicks Download to download, download progress indicated
6. once file download is complete or timeout expires: Link is no longer valid and file is deleted from host machine.



nice to haves
- present QR with link
- folder
    - file by file progress
- compression
- send link by email/sms
- OIDC Support


Security
- no access to host filesystem
- login required to be share but not recieve
- password protects any file information (name/metadata ect)
- rate limit password file shares and logins exponentially per IP per link/user capped at 1 hour.

Download
- incomplete does not tirgger reset
- do not need to permit resume if download dropped. restart only
- progress of download must be shown but this can be part of the browser used
- Clicking Download claims the share for that client. Nobody else can ever claim or download it.
- Only one stream at a time. No resume, so every retry starts from the beginning.
- A stream with no data moving for 1 minute is treated as dropped.
- After a full send, the claimer has 1 minute to retry, then the file is deleted.
- After a dropped stream, the claimer has 10 minutes (admin setting) to retry, then the file is deleted.
- The claimer gets up to 3 retries (admin setting). If the last one drops or completes, delete
- Link expiry stops new claims and retries, but doesn't cut off an active stream.



Users
- not open to public, admin adds new users
- password based login, admin creates or generates and user changes on first login
- has page to see their active shares, the links, and permitts canceling.


Admin
- is also regular user
- make new users
- remove users
- can set user admin
- reset user passwords
- see active link shares including details without needing passwords
- cancel active link shares
- first admin indicated at/before app startup - known as root admin
- only root admin can remove admin permissions from other admin users.


Share Screen
- use classic dotted line round box to drag and drop file onto to share
- indicate estimated upload time after dropped
- password box presented
- click share button to start upload and confirm password
- link presented to recieve screen with a button to auto copy to clipboard

recieve screen
- locked by password, must unlock to see any details
- show file(s)/folder name, file size


Depolyment
- docker
- kubernetes
- bare? open to not doing this

Stroage and Shares
- admin configurable:
    - max nubmer global and per user shares (default 10 and 3 respectively)
    - max share size (3 Gb default)
    - max global storage (10 Gb)

UI
- Reactive for desktop and mobile
- Simple, modern and Intuitive
- Reuseable Storybook components
- Specified Design System

Tech
- Sqlite
- React.js frontend
- Rust axum backend
- Storybook for React components (Can discuss chromatic for testing but not wihtout discussion)
- Docker and Kubernetes/Helm/Flux for deployment
- playwright for UI Testing
- Github Actions for CI/CD