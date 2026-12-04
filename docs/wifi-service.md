# Wi-Fi service

> **Off in GRKU for now.** GRKU has no phone app yet, so releases ship the service off: a release package has no `SERVE.BIN` (the release workflow adds it only with the repository variable `GRKU_WIFI=on`), the resident part of the loader has none of its lines (`WIFI_SERVICE` in `crates/grku-core/src/runtime/loader.rs`), and INSTALL opens the mailbox only when the card has `SCRIPT/GRKU/SERVE.BIN` and the switch file `GRKU/WIFI.ON` (`wifi_enabled` in `runtime/installer.c`). To test the service, set `WIFI_SERVICE` to `true`, build the runtimes with `grku build --serve SERVE.BIN`, package them, and put an empty `GRKU/WIFI.ON` on the card. The rest of this page describes the service as GRKit made it.

The Wi-Fi service lets the GRKU phone app manage the camera over the camera's Wi-Fi. It is `SERVE.BIN`, a program on the card that runs on the camera's Linux. With the service, the app can:

- Read and change the Film Looks, their covers, and their order, and choose the Film Look of the camera.
- Read, add, apply, and change recipes.
- Read and change module settings, the ADJ layout, GRKU Settings, and the shutdown picture.
- Send an official GRKU update, which the person confirms on the camera.

The app finds and joins the camera with Bluetooth and the camera's own Wi-Fi functions. The service does not replace them.

## Lifecycle

The resident loader starts the service with `SCAN.SH serve` when the camera's access point comes up. It stops the service when the access point goes down. The service runs a copy of itself from RAM, so no file on the card stays open while it runs. If the service stops, `SCAN.SH` starts it again a limited number of times.

Each start of the service has a new `bootId`. A camera without a connected phone has no added timer wake-ups.

## Requests

The service listens on port 8080 of the camera, next to the camera's own HTTP API on port 80. Each path starts with `/v1/`. The service answers one request on each connection and then closes it. `/v1/changes` is a WebSocket that stays open and reports which resource changed.

JSON uses camelCase. An error is `application/problem+json` (RFC 9457), with the same shape for each resource. The app reads its `code` field. The `detail` field is only for diagnostics. [`crates/grku-protocol/`](../crates/grku-protocol/) lists each code.

[`crates/grku-serve/src/route.rs`](../crates/grku-serve/src/route.rs) gives each path, its methods, and its body. The areas are:

| Area | Paths |
| --- | --- |
| Camera and service | `/ping`, `/props`, `/changes` |
| Film Looks | `/looks`, `/looks/<id>`, `/looks/<id>/content`, `/looks/<id>/apply`, `/params/looks/order` |
| Recipes | `/recipes`, `/recipes/<id>`, `/recipes/<id>/apply`, `/recipes/order`, `/recipes/undo` |
| Modules | `/modules/catalog`, `/modules/<id>/icon`, `/params/modules`, `/params/modules/<id>`, `/params/modules/order`, `/params/modules/layout` |
| GRKU Settings | `/params/settings`, `/shutdown-picture` |
| Software | `/update`, `/update/cancel` |

## Access

The camera's local network is the trust boundary. There is no account and no Internet login. The service limits access from a web browser:

- The `Host` header must name the local address and port of the service.
- A request with an `Origin` header is rejected, also on the WebSocket.
- Each change carries `X-GRKU-Boot-Id` with the `bootId` that the app last read. Another value returns 409 `context_changed`, because the camera started again.

These checks do not authenticate a native client on the same network. Software code needs an official signature. Data that the app sends is decoded and checked before it is written, and a name from the app never becomes a card path.

## How changes apply

The service sends each setting change through a mailbox in camera RAM ([`runtime/control_mailbox.h`](../runtime/control_mailbox.h)). The App task of the camera answers in its next poll and stores the change as the matching MENU row does. These changes apply at once:

- A setting of a module or of GRKU Settings, and the ADJ layout.
- A Look on or off, the order of the Looks, and the Look that the camera uses. `POST /looks/<id>/apply` chooses a Look as the Film Look row of ADJ does. The Look must show in the camera menu. A Look that is off or on the card only returns 409 `look_off`. A Look that the camera loads at its next start returns 409 `restart_required`.
- A recipe that is added, changed, applied, undone, or deleted.

`POST /recipes` adds a recipe. The body is `{"preset": <id>}`, a preset of the site, or `{"recipe": <recipe>}`, a whole recipe in the JSON of `grku_core::recipes::Recipe`, as one that another person shared. The service checks each value of a recipe against the tables of the camera line. A recipe of another camera line returns 409 `recipe_family`, and an invalid recipe 422 `invalid_recipe`. An added recipe is on and shows in ADJ.

A Look file can carry the film of the Look (feature 128). `capabilities.filmLooks` in `GET /props` is true when the camera takes such a file. A GRKU from before it refuses the file, so the app sends it without the film (`grku_core::effects::without_film`).

The camera reads its Look files only when it starts, so a new or changed Look file applies at the next start. After the service writes or removes the shutdown picture, the camera checks it at once, and the next power-off shows the change.

A GRKU page keeps its rows while it shows, so the camera does not change a value under an open page ([`runtime/control.h`](../runtime/control.h)):

- While the GRKU menu of ADJ shows, a change closes ADJ first. ADJ does not store the row that is highlighted and not confirmed. The service then sends the change again, and it applies.
- While another GRKU page shows, a change returns 503 `camera_busy`. These pages are a development, the GRKU settings pages of MENU, and the information page with a GRKU view. A native page that GRKU opened from ADJ also counts.

If the camera does not answer, the service returns 503. `runtime_busy` means that the change was not sent, so the app can send it again. `runtime_late` means that the camera can still make the change, so the app reads the resource before it tries again.

## Film Looks on the card only

The camera loads each Look in `GRKU/EFFECTS` at its start, so the service puts at most `min(limits.listedLooks, limits.loadedLooks)` Looks there. A Look in `GRKU/STORED` is on the card only. The camera does not read that folder, so the card can keep more Looks than the camera loads.

- `GET /looks` gives the Looks on the camera in `looks` and the Looks on the card only in `stored`. Each Look has a `place`: `camera` or `card`. `counts.stored` and `limits.storedLooks` give the number and the maximum of the Looks on the card only.
- If the service cannot read `GRKU/STORED`, `stored` is empty and `diagnostics` contains `stored_unreadable`. The Looks on the camera stay available, and a change that puts a Look on the card returns 503 `library_unavailable`.
- `PATCH /looks/<id>` with `{"place":"card"}` moves the file of a Look to `GRKU/STORED`. The camera turns the Look off at once. `activeOff: true` lets the service move the Look that is in use. `{"place":"camera"}` moves the file back and turns the Look on. If the camera loaded the Look at this start, the Look is available again at once. Another Look loads at the next start.
- A new Look goes to the card only when the camera has no room.
- In `GET /recipes`, `ready` is false for a recipe whose Look is not on the camera. `effectStored` is true when that Look is on the card only.

A failed move or a power loss can leave the same file in both folders. The service then shows the Look on the camera, and the next change of the Look removes the copy on the card.

## Software updates

1. The app sends a signed package to `PUT /update`. The service checks the signature before it decompresses the other files. The signed statement must name this camera and its firmware.
2. The service writes the files that change to the update folder of the card and reads each one back. It writes the request last. It answers 202 with the request, whose `phase` is `awaitingConfirmation`. The `packageSha256` field of the request is the SHA-256 of the package.
3. The camera shows an Update row on the MOD page of ADJ and in GRKU Settings of MENU. The person confirms the update in one of them.
4. The camera installs the update at its next start.

If the card does not have the space for the update, `PUT /update` returns 507 `card_full`. Its `bytesNeeded` field gives the free bytes that the card still needs. If the service does not accept the package, for example because its signature is not valid, `PUT /update` returns 422 `software_request_rejected`.

If the answer to `PUT /update` does not arrive, or `PUT /update` returns 409 `software_pending`, the app reads `GET /update`. The waiting request is the request of the app only when its `packageSha256` is the hash of the package that the app sent. A request from another phone or from the site is not.

The app can cancel an update with `POST /update/cancel` until the person confirms it. After the confirmation, a cancel returns 409 `software_request_rejected`. If no request waits, a cancel returns 409 `no_software_request`. A cancel of a request that is already cancelled answers 200 with the same request, so the app can send a cancel again. While an update waits, the service rejects other changes with 409 `software_pending`.

The service sends a `software` event on `/v1/changes` only when a request of the app stages or cancels an update. A cancel of a request that is already cancelled also sends the event. It sends no event when the person confirms the update or when the camera installs it. The app reads `GET /update` to see the outcome. After the confirmation, `phase` is `awaitingRestart`. After the install, `status` is `succeeded`.

An update carries no Looks. It does not change a Look file of the card. After the install, the first read of the Looks gives each official Look of an earlier release the colors of the new release: the new service has the official files of its release, and `effects/history.json` lists the bodies of the earlier releases. The Look keeps its name and its cover, and the import library keeps its details. The change applies at the next start, so the Look shows `pending: update` until then. The service does not change a file whose body no release had, or any file while an update waits.

The service keeps a record of each request on the card. With it, the service reports the outcome after a restart or a power loss ([`crates/grku-serve/src/update/`](../crates/grku-serve/src/update/)).

The update folder is `SCRIPT/GRKUNEW`. The install moves each new file from it to its place, so the folder is empty after the install. Before it moves a new file, the install moves the file that it replaces to `SCRIPT/GRKUOLD`. A file that the new package does not have also goes there. A file in `SCRIPT/GRKUOLD` tells a stopped install that this step is done, so the install continues after a power loss. It is not a copy for a rollback.

After a successful install, the service deletes these files the first time that it reads the request, for example for `GET /update` or `GET /props`. It keeps `SCRIPT/GRKUOLD/RECORD.JSN`, the record of the request. The service does not delete a folder, so both folders stay on the card.

## Card access

Linux reaches the card through `ipcufs`, which sends each file operation by path to the RTOS. The RTOS keeps the only file system of the card. The card does not follow all desktop file rules, so the service follows these rules ([`crates/grku-serve/src/update/mod.rs`](../crates/grku-serve/src/update/mod.rs)):

- It does not rename a file over another file, and it does not rename or delete a folder.
- Before it deletes a file in a folder, it looks up each name of that folder. On GR IV, a new name in a folder can stay unfound after a delete until the next start.
- Linux keeps the result of a lookup of a name that does not exist. The service reads a folder to find a file that the camera creates.

## Code

| Path | Contents |
| --- | --- |
| [`crates/grku-serve/`](../crates/grku-serve/) | The service: transport, routes, resources, updates, and the mailbox client |
| [`crates/grku-protocol/`](../crates/grku-protocol/) | The wire contract with the app: the paths, the boot ID header, the connection limit, the problem codes, and the bodies of the props, the Looks, the recipes, the modules, the update resource, and the change events |
| [`runtime/control*.h`](../runtime/) | The commands of the mailbox in the camera runtime |
| [`runtime/menu_update.h`](../runtime/menu_update.h) | The Update row and its confirmation |
| [`crates/grku-core/src/abi/control.rs`](../crates/grku-core/src/abi/control.rs) | The mailbox layout, its commands, and its result codes |
