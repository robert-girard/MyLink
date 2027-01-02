# MyLink product requirements

**Release 1 · Draft for review**

Source document — [Ideation.md](Ideation.md)

[File upload](#3-file-upload) · [Recipient access](#4-recipient-access) · [Download control](#5-download-control) · [Accounts](#6-accounts-and-permissions) · [Limits](#7-limits-and-storage) · [History](#9-share-removal-and-restart) · [Operations and audit](#operational-logs-and-administrative-audit) · [Responsive design and accessibility](#responsive-design-and-accessibility) · [Acceptance tests](#11-acceptance-tests)

## 1. Purpose

MyLink lets a sender give one file to a recipient with a temporary link.
The operator selects the server and installs MyLink.
Release 1 uses Docker.
The recipient can download the file without a MyLink account.

Each share has one file and one link.
Only one browser profile can get a claim for a share.
For a short time, the recipient can use the same profile to start the download again.
The recipient can keep more than one copy of the file.

## 2. Terms

| Term | Meaning |
| --- | --- |
| Sender | A person who uses a MyLink account to make a share. |
| Recipient | A person who opens the link to a share. |
| Share route | The part of the link after the host name that identifies the share. |
| Share ID | An opaque identifier for one share. It lets people match records across views and logs. It grants no access. |
| Sender reference | An optional private label the sender supplies to recognize a share later. It is independent of the file name and link. |
| Route cooldown | The time after share removal during which MyLink cannot use the same route again. |
| Administrator | A sender with permissions to manage accounts, shares and system settings. |
| Root administrator | The initial administrator of the installation. |
| Browser profile | A set of browser data that includes cookies. A private session has a different set of cookies. |
| Claim | The right of one browser profile to download the file. |
| Active share | A share that is available for a claim, has an active stream or has time for a retry. |
| Stream | The transfer of file data from MyLink to a browser for one download attempt. |
| Retry | A new download attempt for the same claim. |
| Expiry time | The time at which MyLink must stop new claims and retries for a share. |

## 3. File upload

### File selection

| ID | Requirement |
| --- | --- |
| UP-01 | MyLink must accept uploads only from senders with an active login session. |
| UP-02 | The **Share** page must have a drop area with a dotted border and rounded corners. The page must show a **Select file** control and support drag and drop. A tap on the drop area or selection of **Select file** must open the file selection dialog. |
| UP-03 | The page must let the sender select one file. If the sender selects a folder or more than one file, the page must show an error. |
| UP-04 | After file selection, the page must show the file name, the file size and an estimate of the upload time. If MyLink cannot calculate the time, the page must show “No estimate available”. |
| UP-05 | The sender can set an optional password for the share. If the sender sets a password, the two password fields must agree before the upload starts. |
| UP-06 | Only the **Share** button can start the upload. File selection must not start the upload. |

### Upload progress and result

| ID | Requirement |
| --- | --- |
| UP-07 | During the upload, the page must show a progress bar, the percentage of data sent and an estimate of the time to completion. |
| UP-08 | MyLink must make the link available only after it receives the full file. The link must open the **Receive** page. |
| UP-09 | The page must show the link and a **Copy link** button. This button must copy only the link to the clipboard. |
| UP-10 | If the upload stops before completion, MyLink must remove the upload data. The page must show an error if the upload stops because of a fault. |
| UP-11 | **My shares** must have **Active** and **History** tabs for the signed-in sender. Active shows each share ID, reference if supplied, file name, link, status and expiry. History shows removed shares under RM-07 through RM-12. |
| UP-12 | The sender can cancel a share on the **My shares** page. |

### Share routes

An example of a share route is `/river-lamp-oak-cloud-moon`.

| ID | Requirement |
| --- | --- |
| UP-13 | MyLink must select three to five words at random for each share route. In release 1, the sender cannot select or change the words. |
| UP-14 | Each word must use lowercase letters. MyLink must put one hyphen between adjacent words. |
| UP-15 | Each active share must have a different route across the installation. If a route is active or in cooldown, MyLink must select a different route. |
| UP-16 | MyLink must reserve each route before it shows the link. If two uploads request the same route, only one can reserve it. MyLink must automatically select a different route for the other upload. |

### Identifying a share

| ID | Requirement |
| --- | --- |
| UP-17 | Generate a unique, random share ID independently of the route. Show it to the sender after publication. Keep it stable through retries, restarts and removal. A new share must get a new ID even if a route is reused. An ID alone must never authorize a request. |
| UP-18 | At creation, let the sender enter an optional reference of up to 100 characters. Only the sender may see it in their own views and API responses. Keep the reference and share ID out of the link, clipboard copy and device share action. |

## 4. Recipient access

| ID | Requirement |
| --- | --- |
| RX-01 | For an available share without a password, the **Receive** page must show the file name, file size and **Download** button. |
| RX-02 | For an available share with a password, MyLink must first show a password field. Until the recipient gives the correct password, MyLink must not send file data or file details to the recipient. |
| RX-03 | This restriction must include page titles, link previews, response headers and data from the application programming interface (API). |
| RX-04 | If the password is correct, the page must show the file name, file size and **Download** button. |
| RX-05 | A page request, link preview or password check must not start a claim. Only a request from the **Download** button can start a claim. |
| RX-06 | Before a download, the page must tell the recipient that only this browser profile can start the download again. |
| RX-07 | The recipient must see the download progress. The browser can show this progress. |
| RX-08 | If the link is not available to this recipient, MyLink must show an error without file details. |
| RX-09 | During the retry time, only the profile with the claim can use the **Retry** button. The page must show the time limit and the number of available retries to this profile. |
| RX-10 | Recipient pages, previews, API responses, headers and downloads must never reveal the share ID or sender reference, even after a successful unlock or claim. |

## 5. Download control

### One claim for each share

| ID | Requirement |
| --- | --- |
| DL-01 | When MyLink accepts the initial download request, it must give the claim to that browser profile. If two profiles can download the file and send requests at the same time, MyLink must accept only one request. |
| DL-02 | MyLink must use a secret in a browser cookie to identify the profile. MyLink must not use the IP address to identify the profile. |
| DL-03 | The link and password must not give a different profile access to the file after a claim. If the recipient erases the cookie, no profile can start a retry. |
| DL-04 | Only one stream can be active for a share at a time. MyLink must reject a second request during a stream. |
| DL-05 | Each retry must start at byte zero. MyLink must reject requests for a byte range. |
| DL-06 | MyLink must count a retry only when it accepts a new attempt after the initial attempt. A rejected request must not decrease the number of available retries. |

### Time limits

A full transfer occurs when MyLink sends the last byte without an error.
A full transfer does not show that the browser saved the file.
An interruption occurs when the connection closes before a full transfer.
The time limit in DL-07 can also cause an interruption.

| ID | Event | Required result |
| --- | --- | --- |
| DL-07 | MyLink sends no file data for 60 seconds during a stream. | MyLink must stop the stream. The result is an interruption. |
| DL-08 | MyLink completes a full transfer. | The same profile has 1 minute to start a retry. |
| DL-09 | An interruption occurs. | The same profile has 10 minutes to start a retry at the default setting. |
| DL-10 | MyLink accepts a retry. | The previous retry timer must stop. The result of this attempt sets the next retry time limit. |
| DL-11 | The attempt stops and no retries are available. | MyLink must remove the share immediately. |
| DL-12 | The retry timer shows zero. | MyLink must remove the share. It must not make the share available again. |
| DL-13 | At the expiry time, no stream is active. | MyLink must remove the share. A retry timer cannot increase the lifetime of the link. |
| DL-14 | At the expiry time, a stream is active. | MyLink must let the stream continue. When the stream stops, MyLink must remove the share. |
| DL-15 | The sender or an administrator cancels the share. | MyLink must immediately stop the stream and remove the share. After cancellation, MyLink must reject all retries. |

If a retry is possible, the retry timer starts when the stream stops.
MyLink must accept a retry only before the expiry time and before the retry time limit.
The default limit is three retries for each claim.
The initial attempt and the three retries give a maximum of four attempts.
A full transfer or an interruption must not set the retry count to zero.

## 6. Accounts and permissions

| ID | Requirement |
| --- | --- |
| AC-01 | The operator must select the root administrator before or during the initial start of MyLink. A restart must not change this account. |
| AC-02 | Only an administrator can add an account. MyLink must not have a public registration page or a public registration API. |
| AC-03 | An administrator can set a temporary password or let MyLink make one. MyLink must use the same procedure for a password reset. |
| AC-04 | At the initial login with a temporary password, the user must set a new password before other operations are available. |
| AC-05 | For an account without administrator permissions, an administrator can remove the account, reset the password or give the account administrator permissions. Only the root administrator can remove administrator permissions. |
| AC-06 | An administrator can see all active shares without a share password. For each share, the list must show the share ID, sender, file name, size, status, start time and expiry time. |
| AC-07 | An administrator can cancel each active share. Administrator permissions, including root, must not give access to another sender’s reference, link, password or file contents. |
| AC-08 | An administrator who makes a share has the same permissions and limits as a sender. |
| AC-09 | Only the root administrator can reset the password of a different administrator or remove that account. |
| AC-10 | No user can remove the root account or its administrator permissions. Only the operator can reset the root password with a recovery procedure on the server. |
| AC-11 | After a password reset or account removal, MyLink must reject all previous sessions for that account. |
| AC-12 | When an administrator removes an account, MyLink must immediately cancel all shares of that account. MyLink must also stop all uploads for that account and remove the upload data. |

## 7. Limits and storage

| ID | Setting | Default value |
| --- | --- | --- |
| LM-01 | Maximum number of active shares for the installation | 10 |
| LM-02 | Maximum number of active shares for one sender | 3 |
| LM-03 | Maximum file size | 3.0 GB |
| LM-04 | Maximum total file storage | 10.0 GB |
| LM-05 | Maximum number of retries for one claim | 3 |
| LM-06 | Time for a retry after an interruption | 10 minutes |
| LM-07 | Maximum lifetime of a link | 24 hours |
| LM-16 | Route cooldown after share removal | 15 minutes |

An administrator can change each setting in the table.
One decimal gigabyte (GB) is 1 000 000 000 bytes.
On the **Share** page, the sender can select a shorter lifetime.
If the sender does not select a lifetime, MyLink must use the maximum lifetime.
The lifetime starts when MyLink makes the link available.

| ID | Requirement |
| --- | --- |
| LM-08 | MyLink must reject a lifetime of zero or less. MyLink must also reject a lifetime above the maximum. |
| LM-09 | Before an upload, MyLink must reserve one share for the sender and the installation. It must also reserve space for the file. |
| LM-10 | MyLink must reject an upload if the new total or file size is more than the applicable limit. The page must identify the applicable limit. |
| LM-11 | MyLink must measure the number of bytes that it receives. If the number is more than the reservation, MyLink must stop the upload and remove the upload data. |
| LM-12 | MyLink must count each active share and each upload reservation as one share. When the link becomes available, the share replaces the reservation. |
| LM-13 | When MyLink removes a share or stops an upload before completion, it must decrease the share count. File data must count against the storage limit until MyLink removes the data. |
| LM-14 | Administrators can set the limits in LM-03 and LM-04 in steps of 0.1 GB. MyLink must show each value in GB with one decimal place. |
| LM-15 | MyLink must use the exact number of bytes for each size check. It must not use the rounded value for this check. |

## 8. Access control

| ID | Requirement |
| --- | --- |
| SC-01 | For each request, the server must do a permission check. Only administrators can manage accounts or see the share lists of other senders. |
| SC-02 | MyLink must use a cryptographically secure random number generator to select the words for the share route. The link must not contain the file name, the share password or the cookie secret. |
| SC-03 | MyLink must use HTTPS for browser connections. The cookie for a claim must have the `Secure` and `HttpOnly` attributes. |
| SC-04 | MyLink must keep only salted password hashes for account passwords and share passwords. MyLink must not write passwords, share routes or cookie secrets to logs. |
| SC-05 | MyLink must keep files in a directory without direct web access. MyLink must not use a file name from a sender as a storage path. |
| SC-06 | MyLink must not let a user select a path or see a directory on the host. MyLink must send the share file only as a download. |
| SC-07 | For a login, MyLink must count incorrect passwords for each combination of IP address and account name. |
| SC-08 | For a share, MyLink must count incorrect passwords for each combination of IP address and link. |
| SC-09 | The initial delay after an incorrect password is 1 second. Each subsequent incorrect password must start a delay of two times the previous delay, up to 1 hour. |
| SC-10 | During the delay, MyLink must reject password attempts for that combination without a password check. These attempts must not change the count or the timer. |
| SC-11 | After a delay of 1 hour, each subsequent incorrect password must start a new delay of 1 hour. A correct password must set the count for that combination to zero. |
| SC-12 | During the delay, the login page or the **Receive** page must show the time until the next password attempt. The countdown must update each second. |
| SC-13 | When the countdown shows zero, the page must let the user try again. No page reload is necessary. |

## 9. Share removal and restart

| ID | Requirement |
| --- | --- |
| RM-01 | When MyLink removes a share, it must immediately disable the link and the claim. MyLink must remove the file from the server. |
| RM-02 | If MyLink cannot remove the file, the link must stay disabled. MyLink must record the error and try again until it removes the file. |
| RM-03 | After a restart, MyLink must keep the expiry time, claim and retry count for each share. It must remove the data from interrupted uploads. |
| RM-04 | If a restart interrupts a stream, MyLink must start the timer in LM-06 when the service is available again. Only the same profile can start a retry. |
| RM-05 | If the restart interrupts the last attempt, MyLink must remove the share. Before MyLink accepts requests, it must remove all shares with an expiry time at or before the restart. |
| RM-06 | For a retry timer that was active before the restart, MyLink must keep the same deadline. A restart must not give more time to a recipient without an active stream. |
| RM-07 | For each removed share, retain only its share ID, sender ID, optional private sender reference, event times and outcome. Erase file details, route, share password hash and claim. Erase the reference with the history entry. |
| RM-08 | The history must show the time when the link became available and the time of removal. If MyLink sent the full file, the history must also show the time of the last full transfer. |
| RM-09 | The outcome must show if MyLink sent the full file. It must also give the cause of removal. The possible causes are cancellation, link expiry, the retry time limit and the retry count limit. |
| RM-10 | Senders can read only their own records in **My shares → History**, including their references. Administrators can also search and filter all senders’ records in **Event history → Share activity** by share ID, sender, time and outcome. This view and its API omit references even for root. Only administrators may configure share history retention as a duration or **No time limit**. |
| RM-11 | The default share history retention is 7 days from removal. At expiry, erase the entry and reference for all views, including after downtime. |
| RM-12 | With **No time limit**, MyLink must keep the share history entry and any reference indefinitely. This setting must not change the removal time of the file. |
| RM-13 | When MyLink removes a share, it must start the route cooldown in LM-16. The cooldown must not count as an active share. |
| RM-14 | During the cooldown, MyLink must keep only a keyed hash of the route and the cooldown deadline in the cooldown record. A restart must not change the deadline. |
| RM-15 | At the deadline, MyLink must erase the cooldown record. The route is available again. If the deadline occurs during a service stop, MyLink must erase the record at startup. |
| RM-16 | If MyLink uses the route again, the old link opens the new share. The previous claim and password session must not give access to the new share. |

## 10. Interface, software and installation

### Responsive design and accessibility

The [design system](docs/design/README.md) includes [responsive layouts](docs/design/responsive.md) for phones, tablets and desktop computers.
The design starts with the smallest screen.
The layout must adapt to the available width between the test sizes.

| ID | Requirement |
| --- | --- |
| UI-01 | At each viewport width of 320 CSS pixels or more, all pages must fit without horizontal scroll. All information and functions must stay available. |
| UI-02 | The design system must give the colors, type sizes, spacing, buttons, form fields, progress bars and error messages. |
| UI-03 | The interface must use the same components for the same functions on all pages. |
| UI-04 | MyLink must use React for the interface. Storybook must show each React component and its applicable states. These states include keyboard focus, progress, errors and completion. |
| UI-05 | Each user must have access to the same tasks on phones, tablets and desktop computers. This requirement includes all administrator tasks for which the user has permission. |
| UI-06 | All pages must operate in portrait and landscape orientations. A change of orientation must keep the selected file, form data, active transfer, claim and timers. |
| UI-07 | Each task must be possible with a keyboard, a mouse or a touch screen. The user must be able to do all tasks without hover or drag actions. |
| UI-08 | The minimum target size for each MyLink button and form control is 44 × 44 CSS pixels. The user must see the keyboard focus indicator. |
| UI-09 | With the screen keyboard open, the user must be able to see the active field and get to the form controls. Password fields must accept paste operations and input from password managers. |
| UI-10 | On a phone, the **Download** button must fill the available content width. Long file names and links must wrap without loss of text. |
| UI-11 | On a phone, the **My shares** page must show one card for each share in a single column. The administrator must be able to open and close the navigation menu. |
| UI-12 | During an upload, the sender must always see the progress indicator and the **Cancel upload** button on the **Share** page. If the sender cancels the upload, MyLink must stop the upload, remove the upload data and release the reservation. |
| UI-13 | The **Copy link** button must stay available if the device has no share menu. If MyLink opens the device share menu, it must supply only the link. |
| UI-14 | All pages must conform to the [Web Content Accessibility Guidelines (WCAG) 2.2](https://www.w3.org/TR/WCAG22/) at Level AA. |
| UI-15 | Each new component must have satisfactory mobile test results before release. Storybook must include phone, tablet and desktop previews for each component. |

### Operational logs and administrative audit

Operators diagnose service problems through operational logs. Root can review administrative actions in **Event history**. Share activity answers whether MyLink sent a file and why it removed the share. Each record type has its own retention policy. See [operational logging](docs/adr/0003-operational-logging.md), [share visibility](docs/adr/0004-share-visibility.md) and the [history UI and audit sequence](docs/adr/0005-history-and-audit.md).

| ID | Requirement |
| --- | --- |
| LG-01 | Emit structured JSON for service events, errors and requests. Include time, level, operation and result. For requests include a request ID, method, status and duration. Include the share ID when the server has identified the share. Operators must be able to retain and rotate these logs across container replacement outside the product UI. |
| LG-02 | Use an explicit list of safe fields. Application, proxy and audit logs must exclude raw request URLs, routes, query strings, headers, bodies, passwords, tokens, cookies, file names and sender references. Apply the same rules to errors and denied requests. Use operation names or route templates. |
| AU-01 | Record root initialization and recovery, account creation and removal, password resets, promotion and demotion, administrative share cancellation, and changes to limits, settings and retention. Include denied administrative attempts. |
| AU-02 | Record server time, actor ID and role or server operator, action, target ID or setting, and result. Use the share ID for a share and safe old and new values for settings. Commit each successful change and its audit entry in the same SQLite transaction. Keep denials even when the attempted change rolls back. |
| AU-03 | Only root can read, search and filter **Event history → Administrative activity** by actor, action, target, time and result. Enforce access on the server. No role may edit or manually delete individual entries. |
| AU-04 | Only root can configure audit retention in **Settings**. Default to 90 days from each event. Purge expired records, including on restart. Share history settings and file removal must never change the audit deadline. |

### Software and installation

| ID | Requirement |
| --- | --- |
| SW-01 | The API must use Rust and axum. MyLink must use SQLite for account data, share records, share history and administrative audit records. |
| SW-02 | The installation must keep the database and share files in persistent storage. A container replacement must have the same result as a restart. |
| SW-03 | GitHub Actions must do the automated tests and build the Docker image. The deployment procedure must use GitHub Actions. The interface tests must use Playwright. |
| SW-04 | Release 1 must include a Docker image and installation instructions. The instructions must include persistent storage, the initial root account and root password recovery. |
| SW-05 | The base Docker Compose installation must keep MyLink private and support the operator’s HTTPS reverse proxy without requiring Nginx. Document trusted proxy and safe logging requirements. Provide Nginx as an optional example. |

## 11. Acceptance tests

The tests use the default settings unless the test gives a different value.
The tests use different accounts or shares as necessary.
All times in a test use the same server clock.

### Sender and recipient

| Test | Condition | Expected result |
| --- | --- | --- |
| T01 | A sender selects two files. Then the sender selects one file and sets two different passwords in the password fields. | The page shows an error for each condition. No upload starts. |
| T02 | In one test, the sender uses drag and drop. In the other test, the sender uses **Select file**. The sender selects **Share** without a password. | The two selection methods are available. Each method shows the file details and upload time estimate before the sender selects **Share**. The page shows the upload progress. After the upload, the sender can copy the link. The recipient can see the file details without a login. |
| T03 | A recipient opens a link to a share with a password. The recipient gives an incorrect password. | The page and the network responses contain no file details. MyLink does not give the profile a claim. |
| T04 | A link preview service opens the link. Then two profiles give the correct password and select **Download** at the same time. | Only one profile gets the file. The other profile cannot get the file after the stream stops. |
| T05 | During a download, the profile with the claim sends a request for a second stream. After an interruption, the recipient changes networks and starts a retry. | MyLink rejects the second stream. The retry starts at byte zero. The recipient has two more retries. |
| T06 | After an interruption, the recipient erases the cookie and opens the link again. | The link and the correct password cannot give the recipient a new claim or a retry. |

### Time limits and removal

| Test | Condition | Expected result |
| --- | --- | --- |
| T07 | MyLink completes a full transfer at 12:00:00. | The same profile can start a retry at 12:00:59. If no retry starts, MyLink removes the share at 12:01:00. |
| T08 | At 12:00:00, the flow of file data stops before a full transfer. The connection stays open. | MyLink stops the stream at 12:01:00. If no retry starts, MyLink removes the share at 12:11:00. |
| T09 | The initial attempt and two retries stop before completion. The recipient starts retry 3. | When retry 3 stops, MyLink removes the share immediately. The result is the same for a full transfer and an interruption. |
| T10 | A sender sets a lifetime of 15 minutes. The link becomes available at 12:00. A stream starts at 12:14 and stops at 12:16. | The stream continues at 12:15. MyLink removes the share at 12:16. No retry is available. |
| T11 | During a stream, the sender cancels the share. In a second test, an administrator removes the account during the stream. | In each test, MyLink stops the stream immediately and removes the share. |
| T12 | The server stops during retry 1. MyLink starts again at 12:00. The expiry time is 12:04. | Only the same profile can use the two available retries. No attempt can start at or after 12:04. |
| T13 | The server stops during a stream at 11:40. The service starts again at 12:00. The expiry time is 13:00. | The same profile can start a retry at 12:09. If no retry starts, MyLink removes the share at 12:10. |

### Permissions and limits

| Test | Condition | Expected result |
| --- | --- | --- |
| T14 | An administrator opens the list of shares of a different sender. The share has a password. | The administrator sees the details in AC-06. The page and API show the share ID and omit the reference, link, password and file contents. Repeat as root. |
| T15 | An administrator tries to reset the password of a different administrator and remove that account. Then the root administrator tries the same operations. | Only the root administrator can do these operations. No administrator can remove the root account. |
| T16 | The installation has 9 active shares and sufficient storage. Two new senders start uploads at the same time. | MyLink accepts only one upload. If this upload stops before completion, MyLink can accept one new upload. |
| T17 | The installation has 8.0 GB of files. A new sender tries to upload a 3.0 GB file and then a 2.0 GB file. | MyLink rejects the 3.0 GB upload. MyLink accepts the 2.0 GB upload. |
| T18 | A recipient gives incorrect passwords for one link from one IP address. Each new attempt starts after the previous delay. | The delays start at 1, 2 and 4 seconds. No delay is more than 1 hour. The count for a different link stays at zero. |
| T19 | A sender has three active shares and tries to upload a small file. Then the sender cancels one share and tries again. | MyLink rejects the initial upload. MyLink accepts the next upload. |
| T20 | An administrator adds a sender and gives the sender a temporary password. The sender tries to upload a file before the password change. | MyLink rejects the upload. After the password change, the sender can upload the file. |
| T21 | A recipient selects **Download**. MyLink sends the full file. The retry timer shows zero. | The link does not give access. MyLink removes the file from storage. History shows the sender ID, share ID, times, full transfer and removal cause. Only the owner’s view includes their reference. No file details remain. |
| T22 | A sender, another sender, an administrator and root request the first sender’s removed share by ID and through their lists. | The owner sees their reference. The other sender cannot retrieve the record. Administrators see the ID without the reference. At 7 days, both views lose the record and SQLite retains no reference. |
| T23 | An administrator selects **No time limit** before a sender makes a share. The sender cancels the share. | MyLink removes the file immediately. After 8 days, the sender still sees the reference and administrators still see the share ID. |
| T24 | An administrator sets a retention time of 2 days. A sender cancels a new share. | MyLink erases the history entry and reference 2 days after cancellation. |

### Interface and installation

| Test | Condition | Expected result |
| --- | --- | --- |
| T25 | The sender uses **Select file**, uploads a file and copies the link. The recipient opens the link and downloads the file. | The file selection dialog opens. Each control and progress indicator is available without horizontal scroll. On a phone, **Download** fills the content width. |
| T26 | The operator installs MyLink with Docker. After an upload, the operator replaces the container and uses the same storage. | MyLink keeps the root account and the share. The recipient can use the same link to download the same file. |

### Storage precision

| Test | Condition | Expected result |
| --- | --- | --- |
| T27 | An administrator sets the file size limit to 2.5 GB. A sender tries to upload files of 2 500 000 000 and 2 500 000 001 bytes, one at a time. | The page shows 2.5 GB for each file. MyLink accepts the smaller file and rejects the larger file. |

### Password delays

Tests T28 and T29 are applicable to the login page and the **Receive** page.
Each test uses one combination from SC-07 or SC-08.

| Test | Condition | Expected result |
| --- | --- | --- |
| T28 | A delay of 4 seconds starts. After 2 seconds, the server receives another password attempt. | The countdown goes from 4 to 0 in steps of 1 second. MyLink rejects the attempt at 2 seconds. The user can try again at 4 seconds. |
| T29 | After a delay of 1 hour, the user gives an incorrect password. After the next delay, the user gives the correct password. | The incorrect password starts another delay of 1 hour. After the correct password, the next incorrect password starts a delay of 1 second. |

### Tests for share routes

| Test | Condition | Expected result |
| --- | --- | --- |
| T30 | A sender makes a share with a password and a share without a password. The sender copies each link. | Each link has a different route. Each route has three to five lowercase words with one hyphen between adjacent words. Each link opens the correct **Receive** page. |
| T31 | The route generator selects a route for an active share. | MyLink selects a different route for the new share. The active link opens the initial share. |
| T32 | Two senders complete uploads at the same time. The route generator selects the same words in the same sequence for each upload. | The senders get different routes. Each link opens only the correct share. |
| T33 | MyLink removes a share at 12:00:00. The route generator selects the same route at 12:14:59 and again at 12:15:00. | At 12:14:59, MyLink selects a different route. At 12:15:00, MyLink erases the cooldown record and can use the route again. |
| T34 | An administrator sets a cooldown of 5 minutes. The sender cancels a share at 12:00. MyLink starts again at 12:03. | The route stays unavailable until 12:05. At 12:05, the route is available again. |
| T35 | After the cooldown, MyLink uses the same route for a new share with a password. The previous recipient opens the old link. | MyLink requests the new password. The previous claim does not give the recipient a retry. |

### Responsive interface tests

Playwright must do T25, T36 through T39 and T51 with Chromium, Firefox and WebKit at each viewport size in the table.
The dimensions are in CSS pixels.

| Layout | Width | Height |
| --- | --- | --- |
| Small phone | 320 | 568 |
| Phone | 390 | 844 |
| Tablet | 768 | 1024 |
| Desktop | 1280 | 720 |
| Wide desktop | 1920 | 1080 |

| Test | Condition | Expected result |
| --- | --- | --- |
| T36 | The sender opens **My shares** with a long file name and a long link. | The full file name and link fit on the page without horizontal scroll. On a phone, the cards form one column. The sender can copy the full link and cancel the correct share. |
| T37 | An administrator uses the navigation menu to add an account, change a limit and cancel a share. | Each task is available. On a phone, the administrator can close the menu. The permissions in section 6 stay in effect. |
| T38 | A sender starts an upload and selects **Cancel upload** before completion. | The sender can see the progress indicator and the button during the upload. MyLink stops the upload, removes the data and releases the reservation. No link is available. |
| T39 | A user operates the controls with the keyboard and then with the mouse. | The user sees the focus indicator during keyboard input. No hover action is necessary. Each MyLink button and form control has a minimum target size of 44 × 44 CSS pixels. |

Tests T40 thru T45 include device checks and a manual accessibility review.

| Test | Condition | Expected result |
| --- | --- | --- |
| T40 | On a phone and a tablet, the sender taps the drop area. The sender rotates the device after file selection and again during upload. | The file selection dialog opens. The selected file and form data stay available. The upload continues without a restart. |
| T41 | The recipient rotates the device during a password delay and during a retry period. | The timers keep their deadlines. The same profile keeps the claim and the available retries. |
| T42 | A user opens the screen keyboard on the login and **Receive** pages. The user tries a password manager and a paste operation. | The user can see the active field. The user can supply the password with each method and send the form. |
| T43 | The sender uses **Copy link** on a device without a share menu. If a share menu is available in MyLink, the sender also opens it. | The clipboard and the optional menu receive only the link. |
| T44 | The team examines each component in Storybook at phone, tablet and desktop widths. | Each applicable state in UI-04 fits the preview. The controls stay available. |
| T45 | The team does automated checks and a manual review of all pages and tasks against WCAG 2.2. | The results show conformity with all applicable Level A and Level AA criteria. |

### Operations, privacy and history

| Test | Condition | Expected result |
| --- | --- | --- |
| T46 | Exercise requests, failures and denials with synthetic secrets, a private reference and a known route. Rotate the logs and replace the container. | The operator can retrieve earlier JSON records. Each request has its own ID. Events for one resolved share carry the same share ID. No forbidden values appear in service, proxy or audit output. |
| T47 | Initialize and recover root, exercise account changes and a denied reset, then simulate failure to write a successful change’s audit record. | Successful changes have matching audit entries. The denial persists without a reset. Failure to record the change rolls it back. Verify again after restart. |
| T48 | Deploy with an external HTTPS proxy and separately with the optional Nginx example. Try direct access and untrusted or ambiguous forwarding headers. | Both installations support secure sign-in. Only the configured proxy can supply the scheme and single client address used for throttling. |
| T49 | Remove a share, restart, then reuse its route after cooldown. Try using the first ID to access either file. | The retained record keeps the old ID. The new share gets a different ID. Neither file is accessible by ID alone. |
| T50 | Submit absent, 100-character and 101-character references in the UI and API. Copy and share a published link, preview it, unlock it and download. | Accept the first two and reject the last. Show the ID to the sender. Only the URL is shared. The recipient receives neither the share ID nor the reference. |
| T51 | Use My shares and both Event history tabs across roles. Search and filter, cancel a share as an administrator and change a limit. Try audit access directly as a non-root user. | The owner can match active and removed shares by ID and reference. Administrators can match the ID only. Root can match the cancellation to its actor and see the limit change. Other users cannot access audit data. |
| T52 | Try changing audit retention as an ordinary administrator and deleting an individual record as root. Test 7-day and unlimited share history alongside default and custom audit retention, including downtime. | Both unauthorized actions fail. Share records follow their own policy. Audit records expire at 90 days by default or the root-configured deadline, including on startup. |

## 12. Exclusions from release 1

Release 1 has no installation procedure without Docker.
The plan for a subsequent release includes Kubernetes, Helm and Flux.

These functions are optional for a subsequent release.

- More than one file for each share
- Folders and progress for each file in a folder
- File compression
- A QR code for a link
- An option for the sender to name the link when the sender makes a share
- Delivery of a link by email or text message
- Login with OpenID Connect (OIDC)
- More than one claim for each share
- upload and/or download file integrity check

Chromatic is not part of the test procedure for release 1.
The project team must discuss Chromatic before it adds this service.
