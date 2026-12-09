## 1.15.0 (2026-12-09)

### Features

- Ported from GRKit 1.7.3. Grain has one Style setting: System, Print, or Slide, in place of Style and Tone. Recipes and Follow Film keep working as before. On GR IV, the live view no longer keeps the colors of Cinema Yellow, Cinema Green, or Hi-Contrast B&W after the ADJ cursor passes Image Control. A look you deleted stays deleted after an update. A power loss while the camera saves settings or upgrades a look no longer leaves a broken file. After Execute, the Update page in MENU waits until the update is ready. A start skips reading looks that did not change.

### Fixes

- Apply a Crop or ratio change after you release a half-pressed shutter, not while the camera focuses.

## 1.14.1 (2026-12-04)

### Fixes

- The install guides, the manual, and the assistant say plainly when to hold MENU (only the first time on each camera, never for an update or a new or formatted card), that the first start after writing the card takes 15 to 20 seconds and up to a minute, how to see the version on the card, and what to do from each earlier version or from GRKit.

## 1.14.0 (2026-12-04)

### Features

- GRKU is free software under the GNU Affero General Public License v3.0 (AGPL-3.0-only), as GRKit is. The parts from GRKit 1.7.1 and earlier stay under the MIT License as well.
- Follow Film, a new row of the Film Look page, sets the grain and halation of a film look's film when you choose the look.
- Film-like grain has a Tone: Print, the grain of a negative printed on paper, or Slide, the grain of a slide film scanned directly. Halation has a Scarlet color, between Red and Orange. Follow Film on the Film Look page sets Grain and Halation for the film of a look.
- Halation has a fifth color, Scarlet: the redder rim of a film with a weak anti-halation layer, between Red and Orange. Recipes hold it, and GRKU from before Scarlet applies Orange for such a recipe.
- Three more film looks from spektrafilm: Portra 800 +1, Vision3 200T on 2393 print (V3 2393 200T), and Verita 200D on 2383 print.
- The GRKU menu and the modules show in Spanish when the camera is set to Español, and the installation guide comes in Spanish too.
- The GRKU menu, every module, and GRKU Settings show in Thai when the camera is set to ไทย, with the words of RICOH's own Thai menu.

### Fixes

- The digits of Battery Percentage are larger and keep a ring in the color of the charge, so the edge of the charge no longer cuts through them.
- The Battery Percentage icon fills by the charge, with black digits.
- Crop has a Crop + Frame mode, which crops the photo and shows the frame of the crop in the uncropped live view.
- Color negative Film Looks keep highlight detail up to the camera's white without changing their colors at normal exposure.
- Fn Highlight below 0 now keeps more highlight detail in Film Looks, as it does in Standard, and keeps the color of each look.
- Bloom and Halation have an Extra Weak level.
- Black-and-white film looks can keep one color, red to purple, in Standard, Vivid, or Positive Film colors, on the Fn page and in RAW development.
- Mode Dial lists Save Current Settings after On and Off.
- After an update over Wi-Fi, the official Film Looks of an earlier GRKU become the ones of the new version at the next start, with their names and covers, and no longer show an unknown source.
- The Recipes lists in ADJ and MENU start with Off, which turns off Film Look, Grain, Glow, and the border and sets Standard with Auto white balance.
- The Fn page of the Solarized looks shows only High/Low Key, Sharpness, Partial Color, and Clarity, as on GR IV Monochrome.
- GRKU on the camera keeps answering the app while the card answers slowly, and two folder listings at the same time no longer mix their files.

## 1.13.0 (2026-11-29)

### Features

- GRKU Plus Everything puts up to 50 film looks on a card, instead of 40.

### Fixes

- `grku package --effects` leaves out the native looks that the camera of the package cannot use.
- On GR IV, a photo taken just before a crop change records in its metadata the crop it was taken with, not the new crop.
- Develop: the looks you chose for your card on the install page come first (On my card), with a filter of their own.
- When two film looks have the same code, which recipes use to name a look, GRKU loads only one, so a recipe never applies the other.
- GR II Positive stays checked when you change the camera, and unlocking it no longer takes room for the copy of another camera.
- License: GRKU is now under the GRKU License (install and use on your own cameras; no copying, changes, or redistribution without permission). The parts from GRKit stay under the MIT License (LICENSE-MIT); versions before 29 November 2026 stay MIT.
- Import a LUT: the icon is one compact row, with its fields behind Edit the icon, as on GRKit.
- Install page: a Chosen filter next to All shows only the looks that go on the card, with their count.
- The labels of the camera's Instant Review menu show in full after a GRKU settings page.

## 1.12.0 (2026-11-28)

### Features

- Battery Percentage in Display Settings shows the battery charge as a number in steps of 2 %.
- The install page can get the GR IV Monochrome looks, Solarized included, and GR II Positive from your own RICOH firmware file, for GR III, GR IIIx, and GR IV.

### Fixes

- Assistant: clearer answers for card troubles (a look that is not in the list is an imported LUT; what to check, in order, when GRKU is not in ADJ; what INSTALL.ERR 47 and 48 mean).
- On GR III and GR IIIx, Cinema Yellow and Cinema Green set Toning in three levels as on GR IV, also in RAW development.
- On GR IV, a crop chosen in ADJ right after a shot waits until that photo is saved, so changing the crop never damages the last photo, and the live view still shows the highlighted crop at once.
- Manual: camera screens on Guides, Date Imprint, Light Leak, Grain, and Border too.
- The manual explains More looks from RICOH (the GR IV and GR II looks from your own firmware file, which camera gets which), the difference between Positive GRII, GR2 Positive, and GR II Positive, Battery Percentage, Cinema Toning on GR III, the GR IV crop that waits for the last photo, the Grain style in recipes, and the smaller copies of Framing and Crop photos for GR WORLD.
- A recipe keeps the Grain style (System or Film-like), and Film-like grain draws only while Grain is on a level other than Off.
- GRKU's own Positive GRII is now GR II Positive (GRKU) on the site and GRII Pos. (GRKU) on the camera, so it is not mixed up with GR II Positive from the GR II firmware file. Cards and recipes keep it.
- Photos with a Framing or Crop size now go to GR WORLD as a smaller copy when it asks for resized photos.

## 1.11.1 (2026-11-27)

### Fixes

- Assistant: clearer answers for card troubles (a look that is not in the list is an imported LUT; what to check, in order, when GRKU is not in ADJ; what INSTALL.ERR 47 and 48 mean).
- The assistant answers more exactly, faster, and for less: each question brings only the few manual pages and facts that match it best (Thai words are matched as words, the manual's pages win a tie, and each Learn topic stands alone), so a prompt is about a third shorter; answers give numbered steps with the exact button and menu names, link the manual section that answers them first, and use only real look ids. A first question that many people ask the same way is answered from a cache for 7 days at no cost (never a follow-up, a photo, or a question with page details or personal data; a new prompt or new site facts start it over), and free conversations send shorter older answers. The admin page shows the cost per message today, the cache hit rate with a switch and a clear button, and the last graded eval of the assistant.
- Manual: camera screens drawn like the camera shows them on eight pages, pictures in the middle of the column; on a phone the looks page keeps only a smaller photo at the top, so the looks have room.
- GRKU Studio has eight Christmas and New Year shutdown pictures with GRKU Plus: the GRKU mascot in a Santa hat, with a gift by the fire, beside a snowman on a snowy night, with hot cocoa by the window, at a New Year party, and with balloons and สวัสดีปีใหม่ 2570, plus a plain evergreen Christmas and a midnight-gold 2027. From November 15 to January 15 they come first in the templates, the rest of the year they wait with the other seasons. Every word sits above the camera's shot counts, and the text stays editable.
- Thai pages load faster: the regular and bold IBM Plex Sans Thai faces are declared in the head of each Thai page, so the text no longer waits for Inter; the medium and semibold faces load after the page; the drawings of the guide and the manual use the font of the page; and long manual pages lay out below the first screen only when it comes near.

## 1.11.0 (2026-11-26)

### Features

- The site has a user manual at /docs/ (คู่มือ in the header, the footer, and the install guide), in all six languages, Thai first: 28 short pages for beginners on installing GRKU, checking the camera firmware, ADJ and MENU, every module and setting with its choices and defaults, GRKU Settings, the mode dial, RAW development, the site (film looks, GRKU Plus, the shutdown picture, Develop, the assistant), and troubleshooting. Each page has numbered steps, "if it does not look like this" tips, pictures of the camera screens drawn from GRKU's own tiles and film boxes, photos shot with GRKU on a GR IV, a search, previous and next pages, and "Ask AI about this page", which opens the assistant with the page in mind. The assistant knows the manual and links to its exact sections. Search and answer engines get a page for each language with its own title, structured data (TechArticle, HowTo, FAQPage), link previews, the sitemap, /llms-full.txt, and the Markdown of each page. The README files and the camera guides point to the manual.

### Fixes

- The assistant knows what to do when holding MENU at power-on shows the camera firmware update screen.
- The assistant takes photos: send a picture of the camera screen or of the files on the card (from the camera or the library on a phone, or paste or drop it on a computer), and it reads the screen, says what it shows, and gives the steps. The photo is shrunk and stripped of its metadata in your browser, goes to the AI only for the answer, and is never stored. Photos have their own daily limit.
- The film-look search on the install page and the Develop page ignores case, spaces, and punctuation; matches the brand, the name and number on the box, the ID, and the kind; knows other names in Latin letters and Thai (fuji, ฟูจิ, โกดัก, พอร์ตร้า, ขาวดำ, b&w, ฟายน์พิกซ์, …); forgives a typo or two in a long word; and puts the exact name first, then names that start with the search, then other names, then near misses. A search that finds nothing names what was searched, offers the closest looks (or the popular ones), Clear search and Show all, and links to make the look from a LUT or a Lightroom preset or to ask for it. The count reads "N looks", and Select all hides when nothing matches. The kinds of film on a phone no longer overlap the count.
- GRKU Plus has a private admin page for the owner at /admin on the Plus service, behind one password: sales today, in 7 and 30 days with a daily chart and the counts by tier, the recent orders with a status filter, a customer search by email, key, payer name, or order id with the key, what the customer owns, the orders, Copy key, Copy a ready Thai message with the key and the steps, and Email the key again; the key emails log whether the mail server took each one (no content); and the AI chat: messages, sessions, and tokens of the day against the caps, each provider working, rate-limited, or failing with its last error, each model against its daily cap, the paid models with their spend this month and today in US dollars against the budgets, refusals and blocked messages, with switches for the chat and the paid models, who may use paid models, the budgets, and the daily limits, which take effect within half a minute. The sign-in allows five tries per device in 15 minutes and closes for an hour after 20 wrong tries from anyone.
- GRKU Plus: after paying, the key shows on a large card with Copy ("Copied ✓") and Download key (.txt), and a line that the key was emailed too and may be in Spam or Promotions. The key stays on screen until the panel closes; closing without copying or downloading it asks once "Did you save your key?". The "I have a key" tab offers "Email me my key again" with the same private answer and the Spam/Promotions hint. The key email is a full HTML page with the key large, carries Reply-To support@grku.app and Auto-Submitted: auto-generated, and the Resend fallback sends the plain-text part too.
- The site has an assistant: the round button at the bottom right of every page opens a chat that answers questions about installing GRKU, cameras and firmware, GRKU Plus, recovery, and photography with the GR, in six languages, and recommends film looks as cards that open them on the Develop page or put them on the card. It knows which page and install step you are on, keeps the conversation on your device, and never changes anything by itself. Everyone can use it with a daily limit; GRKU Plus owners get deeper conversations, more detailed answers, and more messages. The terms of use say how the messages are handled.

## 1.10.1 (2026-11-24)

### Fixes

- The site has a Develop page (/develop/): it gives photos you already have the film looks and the modules of GRKU (Glow, Light Leak, Diffusion, Film Softness, Grain, Date Imprint, Border) with the module code of the camera, built for the browser, in the camera's order and on its 4:2:2 planes, with the date, ISO, and aperture of each photo. Photos stay on the device. Free downloads are up to 2048 px with a small GRKU credit; GRKU Plus downloads every look at full size without it.
- FinePix CCD and FinePix Bright, GRKU's own looks after the bright, airy daylight color people call the FUJIFILM FinePix CCD look: a high-key curve with deep blacks, a pale cyan sky, steel-blue water, warm skin and browns, cool clean whites, quiet color. Bright lifts the mid-tones and highlights further. Free camera looks in a silver FinePix box. The library has 152 looks.
- The kinds of film on the install page wrap onto more lines instead of scrolling sideways. A link with `?look=` opens a look on the Develop page, and Install these on your GR brings the look and modules of the Develop page to the install page.

## 1.10.0 (2026-11-24)

### Features

- Date Imprint has a ninth caption, GRKU ♥ (GRKU <3 in the camera menu), in each look. It comes after CHEERS, so a saved caption keeps its text.
- Grain has a Style setting. Film-like draws the grain of a color negative printed on paper, after the grain model of [spektrafilm](https://github.com/andreavolpato/spektrafilm) by Andrea Volpato: independent grain in each dye layer, so it has color, strongest in the middle tones and none at paper white or in black, and it never repeats. System, the default, keeps the camera's grain, so a camera that had Grain on keeps the grain it had until you choose Film-like. From GRKit pull request #122 by piratenpanda.
- The shutdown screen card of the install page has three plain choices (ready-made, make your own, or off) beside one large preview that names the chosen picture. GRKU Studio places your own pictures as layers: a logo, a cut-out PNG that keeps its transparency, or a photo, added from the toolbar, the Stickers and Background tabs, by dropping a file, or by pasting. A photo chosen on the card can open GRKU Studio with it as the background. Any GRKU Plus purchase now unlocks all of GRKU Studio and the designs: Everything, 25 slots, or one pack.

### Fixes

- The shutdown picture (`GRKU/GOODBYE.JPG`) keeps to about 150 KB where a lower quality allows, so a busy photo takes less space on the card. Photos, designs, and the logo stay at the best quality.
- The thumbnails of the ready-made shutdown designs no longer move up and leave an empty band at the bottom after you choose one.

## 1.9.0 (2026-11-23)

### Features

- ADJ Order in GRKU Settings can give up to four modules their own entry in the ADJ toolbar before GRKU, or hide a module from ADJ while it keeps working.
- Shutdown Screen in GRKU Settings: Custom Picture shows your own picture (`GRKU/GOODBYE.JPG`) when the camera turns off, and Show Text Off hides the text over it. The camera checks the whole picture once after it starts, so a damaged or cut-off file never keeps it from turning off, and a new picture applies at the next start.
- Date Imprint prints in five colors (standard, orange, white, sepia, LED yellow), four sizes (S, M, M-L, L), and four places (bottom right, bottom left, top right, or split: the date at the left and the caption at the right), with an optional soft glow and a caption before the date: THANK YOU, HAPPY BIRTHDAY, I ♥ GR, I ♥ YOU, GOOD TIMES, HOLIDAY, or CHEERS, in the letters of each font. A module page can have up to nine native settings rows. The defaults print the date as before.
- Display Settings in GRKU Settings holds Distance Unit and two new settings. Simplified Info. Battery shows the battery icon in the simplified information of the live view. Effect Icons in Playback shows an icon for each GRKU setting of a photo on the first page of the detailed playback information, with the crop of the photo in the place of the camera's crop badge.
- Diffusion has Film Softness (Off, Low, Medium, High): each recorded JPEG softens as a film scan does, fine detail fades and highlights roll off at their edges, colour softens a little, and faint texture such as grain keeps its bite. It works on its own, with or without a diffusion strength; the Diffusion page in ADJ and MENU now holds two children, Filter and Softness. Off by default, so existing settings do not change.
- Framing adds a 3:4 ratio for vertical half-frame photos.
- Import a LUT on the site also takes a Lightroom .xmp preset: GRKU reads its color settings and makes a film look of them. Settings that change with each photo are only approximate.
- The GRKU section of MENU shows GRKU Settings right after Enable GRKU, then Recipes and the other modules, and MENU returns to the row that you came from. GRKU Settings groups its settings in Shooting Settings, Display Settings, and Shutdown Screen, and its switches list On before Off.
- Mode Dial in GRKU Settings: U1, U2, and U3 can save your camera and GRKU settings together with Save Current Settings, do what P, Av, Tv, and M do, or turn GRKU off, and GRKU turns on or off at P, Av, Tv, M, and Sn (GR IV) separately. After the update, U1 to U3 set to GRKU Off stay Off. A recipe or saved settings on U1 to U3 does not carry over: save it again in MENU, GRKU Settings, Mode Dial, Save Current Settings.
- Photos record their GRKU settings in XMP, so exiftool and other XMP readers show them, also without Film Look (as on GR IV Monochrome) and when playback opens before the camera has saved the photo.
- RAW development has a GRKU row that sets Grain, Glow, Border, and Date for that development only, and it starts from the GRKU settings of the photo, as the DNG records them.
- View on the page of a recipe in MENU shows its settings with icons, ADJ shows them at the left of the live view while the cursor is on the recipe, and the tile of each recipe in ADJ shows the abbreviation of its name.
- The install page puts the shutdown picture on the card: the GRKU logo, a picture of your own cropped to 3:2, one of 11 ready-made designs (a sunset, a sleepy moon, a napping cat, a film roll, a receipt, and more) with your own text, or a picture you make in GRKU Studio, an editor in layers with backgrounds, your photos, text in eight fonts, 65 stickers, frames, and templates for Songkran, Loy Krathong, New Year, and Valentine's Day. Five designs and a part of GRKU Studio are free; GRKU Plus (Everything) unlocks the rest. With GRKU.zip, the picture downloads on its own.
- GRKU Settings has Uncropped RAW: each DNG keeps the whole picture of the sensor, and Lightroom and Camera Raw open it with the crop of the shot, which they can undo. With these crop settings in the file, Lightroom may not apply its own RAW defaults.

### Fixes

- In ADJ, OK on a GRKU value returns to the GRKU list instead of closing ADJ, and Left or Right keeps the highlighted value.
- Bordered photos now show at once and without a shift in playback, and GR IV shows the border in the review after a shot. With a border, the review after a cropped shot shows the border at once, and the picture stays in place when playback opens.
- Crop now works with every aspect and Framing ratio, and in-camera RAW development keeps the 40 and 70 mm crops (57 and 100 mm on GR IIIx).
- The crop badge in the live view looks the same for each focal length.
- Film looks that you uncheck on the site no longer load on the camera after you copy the new package.
- Grain takes less time for each photo on GR III and GR IIIx.
- GRKU installs again on GR IV 1.11 cameras that stopped with error 47.
- The recovery links of the camera guides (PDF) open the recovery appendix of the guide again, now that the install text links to the recovery page of grku.app.
- The camera's own grid lines hide while GRKU draws in the live view, and Guides place the dynamic symmetry lines of XPan and 2.35:1 correctly.
- Saving a user mode no longer clears another one on GR III, and saving it again in the camera menu now drops its GRKU look.
- Order in the MENU page of Film Look, Recipes, Framing, Guides, and Date Imprint sets the order of their choices in ADJ.
- Deleting a photo in playback while the detailed information shows no longer stops the camera.
- Effect Icons in Playback shows the settings of a shot that playback opens right after, not those of the photo before it.
- RAW development keeps the Framing ratio of a photo that has a Border.
- The RAW development preview keeps the Border color with Shading or Clarity, and puts the Shading vignette in the middle of the picture.
- Leaving the name keyboard of Save Settings without OK no longer saves a recipe.
- ADJ previews the recipe under the cursor in the live view, and Undo restores every camera setting that a recipe changed.
- The community recipes of the site are offered on GR IV too, with Cotton Color 400 by Luke Taylor, and Portra 160, Candy Color 400, Lanzarote, Bennet's BW800, and Sisofo Street BW take the settings of their authors.
- GRKU uses less processor time while the camera is on and no setting changes.
- Shared settings now save while a U1, U2, or U3 snapshot is active. Temporary edits in that snapshot remain separate.

## 1.8.6 (2026-11-13)

### Fixes

- The FUJIFILM looks sit on the box of their film instead of a grey box: Provia blue, Velvia green, Astia cream, Acros and Eterna black, Reala Ace green, Pro Neg Std as Pro 160S, Classic Neg red, Classic Chrome dark slate. Reggie's Portra sits on a Kodak Portra box with a green FUJI RECIPE label, and stays a free camera look.
- Four FUJIFILM recipes from Fuji X Weekly, made with the measured recipe model on FUJIFILM's own F-Log2 film simulation LUTs: Kodachrome 64 and Gold 200 (Classic Chrome), Tri-X 400 (Acros), and Reggie's Superia (Classic Neg.). Each is in the box of the film it is named after, with a FUJI RECIPE label.
- Light Leak draws a new leak. Light fogs the film from an edge, a corner, a band, a burn, or a pale streak, along a smoky boundary from value noise, and gathers at its source instead of hazing the frame. Its colour runs from a magenta fringe through red and orange to a warm core (orange, magenta-red, or golden), and it is tinted and screened in, so it never darkens a pixel. Bokeh comes with it: out-of-focus orbs of the leaking light near its source, and a few lens ghosts on the line through the centre. Strong adds a weaker leak from the other edge.
- Light Leak puts its dust, hairs, leak, and scratches in the same place in the photo, its screennail, and its thumbnail, so they no longer jump when the camera shows a photo after a shot. Each one draws its own random numbers in a scale of the frame, not of the plane, and a test checks the main picture against the thumbnail. The scratches are more random: 1-2, 2-4, or 4-7 by strength, short marks and long runs, a wandering drift across the frame, breaks, and an alpha that rises and falls.

## 1.8.5 (2026-11-12)

### Fixes

- Border puts its white or black border around the whole photo: the JPEG grows by the border and the photo keeps every pixel. Thin is 3% and Wide 6% of the short side, and the new Instant is 4% with a bottom three times as wide. In-camera RAW development adds the current border, and on GR IV a large border takes its memory from the image pool, narrower when the pool is low. Border is now a page of the core, so it costs no module memory, and U1 to U3 of the mode dial keep its border and color. Module ABI 2.8.
- Crop at 40 mm keeps the camera on a crop factor it knows: a power-off at 40 mm no longer leaves a factor that the camera without GRKU shows as an error in each live-view frame.
- Distance Unit in GRKU Settings of the GRKU section of MENU shows the Snap focus distances and the manual focus scale in meters or in feet, and a change applies at once. It replaces `GRKU/FEET.TXT`, which GRKU no longer reads: choose Feet in MENU instead.
- The print film looks keep more color in highlights, and saturated colors change more smoothly from one hue to the next.
- Bloom and Halation glow evenly around screens and other large bright areas at Strong, and sit centered on their light at every strength.
- Instax is no longer brighter than the meter reading, so its highlights keep more detail.
- A half-press after you select a built-in Image Control in ADJ now replaces the GRKU Film Look, as OK does.
- A recipe saved on the camera holds the border of the Border module too (its style, and the color of a border that is on), and applying it sets the border. Like the exposure settings, the border is not part of the look: it does not decide which recipe matches, and a recipe from the site without a border keeps the border of the camera. Without the Border module, applying leaves the border out and says so. The recipe file of an earlier GRKU still reads: its recipes hold no border.
- The recipe list in MENU keeps its mark on the recipe that your settings match after Rename and Delete.
- Reggie's Portra, the most popular Fujifilm recipe (by Reggie Ballesteros, published by Fuji X Weekly), joins the film library as a free camera look: FUJIFILM's own Classic Chrome LUT with the recipe's white balance shift, Highlight, Shadow, Color, Color Chrome, and FX Blue applied as the camera does, each measured on FUJIFILM camera JPEGs (`effects/sources/FUJIFILM_RECIPES.md`). Set Grain to Weak, Small for the whole recipe. The library has 146 looks.
- In live view, the GRKU icons move next to the camera's own information in the same row, so they no longer cover the dial guide of Snap mode on GR IV.

#### Crop shows the crop itself in the live view: at 40 and 70 mm the view zooms in, without frame lines, while the camera keeps its own 35 or 50 mm. Movies keep the camera's view. 90 mm (128 mm on GR IIIx) is gone, because the live view cannot zoom that far. The ADJ tiles of the crops name their focal lengths, with their own tiles on GR IIIx.

On GR IV the live view keeps the frame lines of the crop for now: the code of one of its live-view hooks differs in the memory of a GR IV 1.11 from the firmware file, so the install stopped (status 47). GR III and GR IIIx zoom the live view.

## 1.8.4 (2026-11-10)

### Fixes

- The site and `scripts/card.py` write the part of the start script that saves your settings before the start script itself, so a write that stops halfway cannot leave a card that starts GRKU but no longer saves.
- The site describes each FUJIFILM look in plain words, such as "Classic Chrome, a film simulation of the FUJIFILM cameras", instead of the technical note of its source.

## 1.8.3 (2026-11-10)

### Fixes

- The camera starts GRKU again: the start script of 1.8.0 to 1.8.2 had grown to 36.5 KB, and the GR IV refused it with "mem error" when MENU was held at power-on. The script now holds only the steps up to the install (8.5 KB), and the part that saves your settings is a file of its own, `SCRIPT/GRKU/RESIDENT.TTL`. A test keeps both files far below the size that failed.

## 1.8.2 (2026-11-10)

### Fixes

- Date Imprint, Bloom, Halation, and Grain get a Show Icon setting, as Framing has, to hide their icon in live view.
- The GRKU icons of the live view sit level with the text next to them, on the line of the focus distance.

## 1.8.1 (2026-11-10)

### Fixes

- The ADJ button closes the Recipes page without applying the highlighted recipe, running Save Settings, or Undo; only OK acts there.
- A recipe that you save on the camera now holds the exposure settings too, and applying it sets them. A recipe from the site that leaves them out keeps those of the camera.
- In live view, the GRKU icons show at the right of the second row, so they no longer cover the white balance shift.

## 1.8.0 (2026-11-10)

### Features

- Ten film simulations of the FUJIFILM cameras join the film library: Provia, Velvia, Astia, Classic Chrome, Classic Neg, Pro Neg Std, Reala Ace, Eterna, Eterna BB, and Acros. Each is a fit of the official FUJIFILM 3D LUT (F-Log2 to BT.709, GFX ETERNA 55), nine at grade A and Reala Ace at grade B. They sit with the camera looks, in a silver box, and are free: they take no slot and are in no pack. The library has 145 looks.
- GRKU supports the firmware that Ricoh released on 2026-11-10: GR III 2.21, GR IIIx 1.71, GR IV 1.21, and GR IV Monochrome 1.11. The GR III and GR IIIx packages hold a core file for 2.10 and one for 2.21, and the GR IV package one more for 1.21; the camera picks the one of its firmware at power-on. Crop, Recipes, the mode dial, and the keyboard of recipe names have their addresses in the new firmware too, checked against Ricoh's files. Not run on a camera with the new firmware yet.

### Fixes

- ADJ keeps opening where it closed last time after each power-off, not only after the first one.
- ADJ opens on GRKU after power-off when ADJ closed there last time, and on the same module row.

## 1.7.0 (2026-11-09)

### Features

- Thai installation guide: every camera has its guide in Thai as a PDF, and the ZIP from the Thai site carries it. The camera menus stay in English, because the camera has no Thai font. The guides no longer mention GRKit.

### Fixes

- The site builds GRKU.zip and writes the card for GR IV and GR IV Monochrome again: it stopped when the release had no build for the 1.20 firmware of the 30th Anniversary cameras (gr4-1.20-0528), which Ricoh does not publish. The site now leaves that build out, as the release packages do.
- The guides and the site show the card after copying `SD_ROOT` and the camera while MENU is held, and their screenshots say GRKU. The guides no longer print the repository address, and the terms name the feedback link of grku.app as the contact.
- The Thai site builds GRKU.zip and writes the card again: it failed with "เตรียม GRKU.zip ไม่ได้" because the package did not know the Thai language.

## 1.6.0 (2026-11-09)

### Features

- The new Border module paints a white or black edge over each photo, 3% or 6% of its width, as a print border.
- The new Crop module crops photos to 35, 40, 50, 70, or 90 mm, with a live view and a crop badge to match.
- New Diffusion module (`DIFFUSE.GRM`), after Glow in ADJ: the glow of a Black Pro-Mist diffusion filter at 1/8, 1/4, or 1/2 on JPEG photos, with a Black Mist veil over the shadows (Light or Heavy) and the blue or amber horizontal Streak of an anamorphic lens from point lights. Fn opens its settings. It is ported from the HDF Glow module of the MustafaCisse fork (MIT), without its halation ring, which Glow already has.
- Enable at Start in the GRKU section of MENU decides whether GRKU is on after each start: On, Off, or Keep Last.
- With `GRKU/FEET.TXT` on the card, the snap focus distance labels show feet (1', 3', 5', 7', 8', 16') instead of meters; `scripts/card.py feet on` writes the file.
- The film library has 104 looks: 83 new ones fitted from the film emulation presets of Pat David (CC BY-SA 4.0) and from t3mujinpack (MIT), with Ilford, Agfa, Polaroid, Fuji instant, Lomography, and Rollei films, the Kodak and Fuji slide and negative films that were missing, and black-and-white films. A package carries 40 of them; `GRKU-film-library.zip` has every effect file to copy into `GRKU/EFFECTS` on the card.
- Light Leak, a new module: a vignette, dust and hairs, a light leak, and scratches on JPEG photos, each Off, Light, Medium, or Strong, or the presets Faded, Dusty, Leaky, and Expired. They fall differently on every shot and follow the upright picture. Ported from the Overlay module of the kkasemsa fork.
- U1, U2, and U3 of the mode dial can keep your GRKU settings, framing included, apply a recipe, or turn GRKU off, and your own settings come back when you turn away; set them up in MENU or on the site.
- GRKU ships no fast-boot firmware: the Fast start page, its links and FAQ entries leave the site, and packages carry only the card scripts. GRKU stays a script on the SD card.
- GRKU loads with one request to the camera's Linux at each power-on: the core scans, installs, and reports in one process, reads each module and effect file once, and posts its progress to the loader in RAM, so the start makes about half the card requests of before. The boot log in `GRKU/BOOT.TXT` keeps its lines, and an empty `GRKU/DIAG` file writes `GRKU/DIAG.TXT` with the Linux side of the camera and the speed of the card at the next start.
- An effect can bring its own 40 x 40 icon as a PNG in its definition (`icon: {"png": ...}`), in color, as ahonn/GRKit#38 proposed. Every look in the catalog now shows a film box end flap in the colors of its brand.
- Every Film Look icon is now a film box in the colors of the real box, with the brand band, the name, and the speed in Roboto Condensed, and the menu tiles are small color pictures: a film canister for Film Look, a landscape cropped to each ratio for Framing, the guide lines for Guides, an orange date stamp for Date Imprint, a lamp at night for Glow, a grainy picture for Grain, and GRK on a strip of color film in the ADJ toolbar. Each box icon carries a film type stripe (orange negative, blue slide, gray black-and-white, teal motion picture, rose instant). The library has 135 looks: GR2 Positive from the Imprint repository (Apache-2.0), Positive GRII, a look of GRKU itself after the Positive Film setting of the GR II, and 15 new ones from the Fotufilm film profiles (CC BY-SA 4.0), with CineStill 800T and 400D, Harman Phoenix 200, the LomoChrome films, instax, Agfachrome, Kodacolor 100, Pro 160NS, and F-64D. The 40 effects of a package follow the 2026 popularity research in `docs/popular-films-2026.md`.
- Recipes save a look on the camera, or bring recipes from the site, and switch Film Look or Image Control, grain, glow, white balance, and the correction and exposure settings in one step in ADJ, with Undo; MENU lists, applies, renames, and deletes them.

### Fixes

- Guides adds the Golden Spiral and Dynamic Symmetry of GRKit 1.5.2, with color tiles; the About row names GRKU's own site.

## 1.5.2 (2026-11-08)

### Fixes

- With the fast-boot firmware, GRKit still loads when the fast start fails, instead of showing an error.
- Guides adds a golden spiral and dynamic symmetry, and in ADJ, Fn turns the spiral to the next corner.

## 1.5.1 (2026-11-07)

### Fixes

- Bloom and Halation at Strong now glow visibly around lamps indoors and at dusk.
- In in-camera RAW Development, Fn on a Film Look adjusts its settings for that picture, as it does for a native Image Control.
- On the site, Edit changes the name and the icon of an imported LUT film look, without a new import.

## 1.5.0 (2026-11-06)

### Features

- With the optional fast-boot firmware, which grkit.app makes from the official firmware, GRKit loads soon after power-on.

### Fixes

- With Bloom and Halation both on, bright areas such as a sky or a screen no longer show rectangular patches with some Film Looks.

## 1.4.4 (2026-11-06)

### Fixes

- Photos with a Film Look now use the Shading and Clarity of its Fn adjustments, and no longer take the Shading, Clarity, or grain of the native Image Control, such as the grain of Hi-Contrast B&W.

## 1.4.3 (2026-11-05)

### Fixes

- On GR IV, MENU on the Glow page after Bloom or Halation returns to the GRKit section instead of playback.

## 1.4.2 (2026-11-05)

### Fixes

- In ADJ, Glow shows its name before its value, for example "Glow: Off", as the other modules do.
- Choose the color of Halation: Red, Orange, Gold, or White.
- GR IV Monochrome no longer loads Film Look, whose effects are made for color sensors.

## 1.4.1 (2026-11-04)

### Fixes

- Photos with Grain or Date Imprint save faster, most of all upright date stamps on portrait photos.
- In Guides Only mode, guides now line up with the composition frame instead of crossing the dark area outside it.

## 1.4.0 (2026-11-04)

### Features

- Add the Fujicolor C200, UltraMax 400, and Provia 100F film looks, and Cinema Yellow and Cinema Green from GR IV firmware for GR III and GR IIIx.
- Add a Guides Only mode for composition without cropping photos, with guides that also follow the camera’s native aspect ratio.
- Add Bloom and Halation to JPEG photos, with separate strength controls and the option to use both effects together.
- Write the name of the film look into each JPEG as a keyword, so that Lightroom and other photo catalogs can find photos by look.
- In-camera RAW development and Resize keep the framing and film look, and RAW development keeps the capture date and can apply another film look or Framing ratio.
- Show the Framing ratio, Date Imprint format, Grain, Bloom, and Halation in the viewfinder, with clearer Date Imprint, Glow, and Grain icons in ADJ.

### Fixes

- Fix missing composition guides after aspect ratio changes and preserve native RAW framing and digital crop settings when cropping JPEG photos.
- Make date stamps more reliable when photos are saved.

## 1.3.5 (2026-10-31)

### Fixes

- The exposure box of ISO Setting no longer stays over GRKit in ADJ.
- In ADJ, a touch on a GRKit row now selects it as on a native entry, and no longer changes the setting that was selected before GRKit, such as Outdoor View Setting.
- GRKit installs up to 40 effects, instead of 20, Film Stock and Options in MENU list all of them, and Film Look in ADJ scrolls through them as a native list.
- On GR IV 1.20, GR IV HDF 1.20, and GR IV Monochrome, the Fn adjustments of an effect change its own Shading and Clarity, and no longer change the Shading of the native Standard.
- Enable GRKit, a switch in the GRKit section of MENU and in ADJ, turns all modules off and on again at once, and keeps the settings of each module.
- While Film Look is off, the viewfinder shows the native Image Control icon, and turning Framing on or off changes the crop of the next picture at once.

## 1.3.4 (2026-10-30)

### Fixes

- ADJ opens as usual again after the Fn adjustments page was left for playback or MENU.
- In MENU, a module settings page shows its whole title, and ADJ Order lists only the modules that ADJ shows.
- On GR IV, a photo in an aspect ratio set in the camera menu keeps its full size, where a saved Framing ratio of 5:4, 1:1, or 7:6 cropped it.
- The camera no longer stops when a MENU item with its own list, such as ISO Setting, was opened before GRKit loaded and is opened again after it loads.

## 1.3.3 (2026-10-29)

### Fixes

- The Fn adjustments of a Film Look effect stay on screen after a half-press, where they showed and changed the native Image Control settings.
- GRKit loads again on every start with a new card, after an update, and with cards that macOS copied files to, where 1.3.1 and 1.3.2 could miss GRK, Film Look, or effects.

## 1.3.2 (2026-10-29)

### Fixes

- The viewfinder shows DATE while Date Imprint is on.
- Framing has a 7:6 ratio, the 6x7 frame of medium-format film.
- Grain has an Extra Strong level, half again as strong as Strong.
- The histogram reaches its right edge and shows the clipping line again while a Film Look effect is on.
- GRKit is in Korean on a camera set to 한국어, and on grkit.app and in its guides, and a module built for an earlier GRKit must be built again with a Korean text file.
- GRKit loads again on the first starts with a new card or after an update, where 1.3.1 could stop with no GRK in ADJ.

## 1.3.1 (2026-10-28)

### Fixes

- GRKit now loads in about 40% less time after power-on on GR III and GR IIIx, and in about half the time on GR IV.
- On GR III and GR IIIx, medium and large grain no longer make the camera slow to save a photo, open playback, or turn off.
- GRKit holds up to 10 modules, and ADJ Order lists all of them in one MENU row.

## 1.3.0 (2026-10-27)

### Features

- Updates keep your settings and effects: delete the old SCRIPT folder and copy the new one, or update on grkit.app, which also keeps those of GRKit 1.2.
- Date Imprint has a Position setting: Upright keeps the date at the bottom right of vertical photos.
- Image Control in GRKit is now called Film Look.
- Framing keeps a 3:2 viewfinder for every ratio, and can show a black mask or frame lines and hide its label.
- Grain has a Size setting: Auto (by ISO), Small, Medium, or Large.
- Guides can be white or yellow, opaque, and shown while DISP hides the camera information.
- All GRKit settings are now in MENU, at the end of the Customize tab, where you turn features and their options on or off at once.
- In Chrome or Edge on a computer, grkit.app installs, updates, and uninstalls GRKit directly on the SD card.

### Fixes

- The highlight warning shows the brightest areas again while a Film Look effect is on.

## 1.2.1 (2026-10-24)

### Fixes

- Packages add the Ektachrome E100, Eterna 500T, Instax, Double-X 5222, and HP5 Plus 400 effects, and no longer include Portra 160, EXR 200T, and FP-100C.
- Framing offers XPan, 2.35:1, 16:9, 4:3, 5:4, and 1:1 on every camera, and uses the camera's own aspect ratio where it has one.
- GR IV Monochrome firmware 1.10 is supported as experimental, with the GR IV package.
- One GR IV package installs on firmware 1.11 and 1.20, and the 1.20 firmware that GR IV 30th Anniversary Edition cameras have from the factory is supported as experimental.
- The live view builds the curves of an effect only when they change, Framing does less work to draw the area outside the photo, and GRKit saves menu selections to the card only after they stop changing, so the camera uses less power.
- The shooting screen shows GRKit for a few seconds when GRKit has loaded.
- Menu icons, effect icons, and the Framing label use Roboto Condensed, which looks like the camera's own text.
- Vision3 500T now looks like the film printed on photo paper and scanned, as CineStill 800T is, and the motion picture print version is removed (Eterna 500T gives that look; delete `SCRIPT/PLUGINS/EFFECTS/1A3DC043.GRF` from the card if the menu shows Vision3 500T twice).

## 1.2.0 (2026-10-22)

### Features

- OK on Date Imprint in the GRK menu opens its settings, where Date Look selects the digits of the date imprint: the classic seven-segment digits, the dot matrix of the GR1s, or the digits of the GR II.
- Color film looks and imported LUTs follow their source more closely with the camera's hue-sector color stage, in photos and in the viewfinder.
- Fn on the Image Control row of the GRK menu opens the adjustments of the selected effect.
- GR III and GR III HDF firmware 2.20 and GR IIIx and GR IIIx HDF firmware 1.70 are supported as experimental, with the same package as 2.10 and 1.60.
- GR IV and GR IV HDF firmware 1.20 are supported as experimental, with a package of their own.

### Fixes

- Guides draw 2-pixel lines in the color of the native grid guide, at the positions of the native thirds.
- GRKit starts 2 seconds later after power-on, which avoids a stop of the camera when the script talks to the camera before it is ready.
- Playback shows the Fn adjustments of the effect that took the photo, not the parameters of the camera's Image Control setting.
- The date stamp is white on monochrome pictures, including the camera's monochrome Image Control types and GR IV Monochrome.

## 1.1.1 (2026-10-21)

### Fixes

- On another build of firmware 1.11, GR IV and GR IV HDF no longer stop when GRKit loads.
- The GRK icon in the ADJ toolbar has the size of the native toolbar icons.
- Guides hide while DISP hides the live-view information, and the Framing ratio label shows only with the full display.
- The GRKit menu icons have the size of the native list icons, and their text keeps clear of the frame.

## 1.1.0 (2026-10-20)

### Features

- Left and Right on a GRKit page move to the next ADJ entry, as they do on the GRKit root.
- OK or an ADJ press on a GRKit page selects the highlighted row and closes ADJ.
- GRKit opens on the row that was last used, and ADJ opens on GRKit if ADJ closed while GRKit was open.
- GRKit in ADJ shows all of its rows and scrolls a long page one row at a time, as a native ADJ entry does.
- Add a Date Stamp style with the day first and the time: `D M 'YY  H:MM`.
- Add a Guides style that shows the thirds grid and the center cross together.

### Fixes

- The About row of the GRKit menu shows a VER icon, so the GRKit root shows only one GRK icon.
- An ADJ press or one MENU press on the GRKit root closes ADJ.
- GR IV and GR IV HDF install effects from an exFAT card with long file names, such as the `._` files that macOS writes.
- On another build of firmware 1.11, GR IV and GR IV HDF install GRKit, or stop with status 47 and list missing addresses in `INSTALL.ERR`.
- The camera runtime has room for more plugins, and saved selections, Fn adjustments, and effects keep working after the update.

## 1.0.1 (2026-10-19)

### Fixes

- Show the film numbers 5219, 5207, and 5293 on the icons of Vision3 500T, Vision3 250D, and EXR 200T, in the camera menu, the viewfinder, and playback.
- Remove the experimental label from GR IV and GR IV HDF firmware 1.11, after a user tested GRKit on a GR IV.
- Support RICOH GR III HDF and GR IIIx HDF. They run the GR III 2.10 and GR IIIx 1.60 firmware and use the same packages, and the site shows each with its base camera.
- Draw the film icons on the site with web fonts, so they stay sharp. The camera keeps its 40 x 40 pixel icons.
- Show the film number under the name of each motion picture and aerial film look on the site, for example "5219 · 2393 print" under Vision3 500T.

## 1.0.0 (2026-10-19)

### Features

- Add GRK, a sixth entry of ADJ mode, with five modules: Image Control, Framing, Guides, Date Stamp, and Grain.
- Add 16 film looks to Image Control, with film cover icons and a live-view preview.
- Adjust each film look with Fn. The adjustments stay with that look and do not change the native Image Control settings.
- Show the GRKit version in the last row of GRK.
- Support RICOH GR III firmware 2.10 and GR IIIx firmware 1.60. GR IV and GR IV HDF firmware 1.11 support is experimental.
- Add the GRKit site, which builds a package in the browser from the selected camera, modules, and effects.
- Preview the effects on a GR IIIx sample or on your own DNG. The site develops the RAW data in the browser.
- Show the camera menu, the site, and the guides in English, Simplified Chinese, Traditional Chinese, and Japanese.
