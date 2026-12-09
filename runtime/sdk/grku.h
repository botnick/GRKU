#ifndef GRKU_SDK_H
#define GRKU_SDK_H
/* The interface between a GRKU module and the core. A module includes only
   this file. It runs on the RTOS of the camera, in Thumb code, and calls the
   core only through the functions that this file declares. The installer
   links each call at boot (crates/grku-core/src/grm.rs).

   A module describes itself with one constant descriptor, `grku_module`
   (GRKU_MODULE). It has no init function: the installer reads the
   descriptor and registers the module, but it cannot run module code.

   Module code runs on the stacks of firmware tasks: a function may use at
   most 1536 bytes of stack, which `grku module build` checks. */

typedef unsigned int u32;
typedef unsigned short u16;
typedef unsigned char u8;
typedef signed int s32;

/* The ABI of this file. The installer loads a module whose major version
   equals that of the core and whose minor version is not larger. A minor
   version adds functions, registration types, or trailing descriptor fields. */
#define GRKU_ABI_MAJOR 2U
#define GRKU_ABI_MINOR 12U
#define GRKU_ABI (GRKU_ABI_MAJOR << 16 | GRKU_ABI_MINOR)

/* ---- overlay.layer -------------------------------------------------------- */

/* A 32-bit drawing surface of 720 x 480 pixels over the still live view. A
   pixel holds red in its low byte, then green, blue, and alpha in its high
   byte (bytes R, G, B, A in memory), as the native graphics layer reads it.
   `area` identifies the displayed ratio: 0 for 3:2, otherwise a CORE.ASPECT
   ratio value. `box` is {left, top, right, bottom}. Each layer receives the
   framing area: the crop, or the composition frame in guides-only mode.
   Without one, a layer bound to CORE.ASPECT receives area 0 and other layers
   receive the native photo area. A crop (CORE.CROP) frames the center of
   that area: a layer bound to CORE.CROP receives the frame of the crop with
   the crop value as `area`, or area 0 without a frame, and other layers,
   except those bound to CORE.ASPECT, receive the frame as `box`. ADJ
   previews supply the highlighted ratio or crop. */
#ifndef GRKU_CORE_SURFACE
typedef struct {
    u32 data;
    u32 stride;
    u32 area;
    const u16 *box;
} Surface;
#endif

/* The pixels at an address of the surface. A host test maps the addresses
   to its own buffer. */
#ifndef GRKU_PIXELS
#define GRKU_PIXELS(address) ((volatile u32 *)(address))
#endif
/* The pixel at (x, y). */
#define SURFACE_PIXEL(s,x,y) (GRKU_PIXELS((s)->data+((y)*(s)->stride+(x))*4)[0])

#define GRKU_CONDITION_EQUALS 1U
#define GRKU_CONDITION_NOT_EQUALS 2U
typedef struct {
    u32 setting;
    u32 comparison;
    u32 value;
} GrkuCondition;

/* A drawing layer. The core calls `paint` for each draw of the live view
   with the value of `setting` (see GRKU_USE), and does not call
   it while the value is 0, so a layer that is off costs nothing. With
   GRKU_NO_SETTING, the value is always 1. While the page of the setting is
   open in ADJ, the core paints the highlighted value on the ADJ canvas.
   Layers paint in ascending `order`. The official layers give their orders
   in their module.toml: the Framing mask at 10, the Crop mask at 15, and
   Guides at 20. */
#define GRKU_LAYER_FOLLOW_DISP 1U /* off while DISP hides the native information */
#define GRKU_LAYER_FULL_DISP 2U   /* on only while DISP shows the full information */
#define GRKU_LAYER_LIVE_ONLY 4U   /* not on the ADJ canvas */
typedef struct {
    u32 size;
    u32 flags;
    void (*paint)(const Surface *s, u32 value);
    u32 setting;
    u32 order;
    /* Since ABI 2.3. All conditions must match before this layer is active.
       Zero conditions and a null pointer keep the ABI 2.0 behavior. */
    u32 condition_count;
    const GrkuCondition *conditions;
} GrkuLayer;

/* Live-view labels of the core (overlay_label): the GRKU cue, the name of
   each capture area (Surface.area), such as "XPan", and the sign that Date
   Imprint is on. A label keeps its number in each release. Capture areas 1
   to 7 have the labels of the same number. A later area, such as 3:4 (8),
   names its label through the core as LABEL_RATIO_AREA | area (since ABI
   2.7; a core before it has no such area). */
#define LABEL_GRKU 0U
#define LABEL_RATIO_AREA 0x100U
#define LABEL_RATIO(area) ((area) < 8U ? (area) : LABEL_RATIO_AREA | (area))
#define LABEL_DATE 8U
/* The Date Imprint formats, YMD to DMY HM, follow DATE (since ABI 2.3). */
#define LABEL_DATE_FORMAT(style) (LABEL_DATE+(style))
/* The top of a label in the second row of the native live-view text, and
   the left edge of a label that lines up with the native icons. A capture
   area label is at most 80 pixels wide, so a second label of the row starts
   at LABEL_NEXT_LEFT and never covers it. */
#define LABEL_TOP 45U
#define LABEL_LEFT 7U
#define LABEL_NEXT_LEFT (LABEL_LEFT + 88U)
/* Draw a label of the core with its top left at (left, top), in the style of
   the native live-view text. A label that does not fit draws nothing. */
#ifndef GRKU_CORE_SURFACE
void overlay_label(const Surface *s, u32 label, u32 left, u32 top);
#endif

/* ---- settings -------------------------------------------------------------

   The core stores the value of each setting, and the resident loader saves
   the values of settings with GRKU_SETTING_SAVED in the state file. A value
   is 0 to values - 1, initially default_value (0 for older modules). INSTALL restores
   the saved values before the core starts, and the user can change a value
   at any time, so read a setting each time that you use it, and do not keep
   a copy. A handle names one
   setting: GRKU_SETTING(n) is setting n of this module, and GRKU_USED(n)
   is used setting n (GrkuModule.uses).

   The core has public settings of its own, its capabilities. A module uses
   one by its name, and the core applies its value:

     CORE.TONE    the effect of still pictures and the live view: 0 Off,
                  then each installed effect in the order of Image Control.
                  The core installs the effects only for a module that uses
                  it. A page of CORE.TONE gets its rows from the core.
     CORE.GRAIN   5 values: the grain of recorded pictures, 0 Off, 1 weak,
                  2 medium, 3 strong, 4 extra strong.
     CORE.GRAIN_SIZE  4 values: the grain size, 0 Auto (by the ISO of the
                  shot), 1 small, 2 medium, 3 large.
     CORE.ASPECT  9 values: the composition ratio, 0 Off, 1
                  XPan 65:24, 2 16:9, 3 4:3, 4 2.35:1, 5 1:1, 6 5:4, 7 7:6,
                  8 3:4. Value 8 since ABI 2.9. Each camera offers some of
                  them, and a choice page shows only those. Selecting a
                  nonzero ratio sets native 3:2 in both modes. Crop mode crops
                  it; guides-only displays the frame without that crop. Off
                  preserves the current native aspect.
     CORE.ASPECT_MODE  2 values: 0 Crop (default), 1 Guides Only. A module
                  without this capability retains crop behavior. Changing
                  only this mode preserves the native aspect.
     CORE.CROP    5 values: a focal-length crop, 0 Off, then 35, 40, 50, and
                  70 mm of a 28 mm lens (the same factors of the 40 mm lens
                  of GR IIIx). The live view shows the crop, or its frame
                  (Surface).
     CORE.CROP_MODE  3 values: 0 crops photos, in every aspect and Framing
                  ratio (default), 1 shows the frame only. Since ABI 2.6.
                  2 crops photos and shows the frame in the uncropped live
                  view. Since ABI 2.8.
     CORE.BORDER  4 values: a border around each recorded picture, 0 Off,
                  1 Thin, 2 Wide, 3 Instant. The picture keeps its pixels and
                  the JPEG grows; plane filters see the picture without the
                  border. Since ABI 2.8.
     CORE.BORDER_COLOR  2 values: 0 white, 1 black. Since ABI 2.8.
     CORE.RECIPE  no value: the camera recipes, which hold and set the
                  other capabilities that loaded modules use. A page of
                  CORE.RECIPE gets its rows from the core. Since ABI 2.7. */

#define GRKU_SETTING_PUBLIC 1U /* other modules can use it */
#define GRKU_SETTING_SAVED 2U  /* the value survives a restart */
/* Since ABI 2.4: the rows of the setting show only on a camera with a color
   sensor. On GR IV Monochrome the installer leaves them out of each page, and
   the setting keeps its value. It cannot be the first row of a page. */
#define GRKU_SETTING_COLOR_ONLY 4U
/* The handle of an optional used setting that no module has. */
#define GRKU_NO_SETTING 0xffffffffU
/* The setting of a page or a layer: n for setting n of
   this module, or GRKU_USE(n) for used setting n. The installer does not
   register a page or a layer of an optional used setting that no module
   has. */
#define GRKU_USE(n) (0x80000000U | (n))

typedef struct {
    u32 size;
    /* 1 to 15 characters A-Z, 0-9, or _. The full name is <module ID>.<key>. */
    const char *key;
    /* 1 to 65536. */
    u32 values;
    u32 flags;
    /* Used when no valid saved value exists. Less than values. Since ABI 2.1. */
    u32 default_value;
} GrkuSetting;

/* What the installer gives this module (the import grku_self). */
typedef struct {
    u32 settings;      /* the handle of setting 0 of this module */
    u32 setting_count;
    u32 tiles;         /* reserved */
    u32 uses[];        /* the handle of each used setting */
} GrkuContext;
extern const GrkuContext grku_self;

/* The value of a setting, or 0 for GRKU_NO_SETTING. */
u32 setting_get(u32 handle);
/* Set a setting. A value out of range does nothing. */
void setting_set(u32 handle, u32 value);

/* The asm keeps the compiler from folding the field offset into the address
   of the import, which the installer fills as one whole word. */
static inline const GrkuContext *grku_context(void)
{
    const GrkuContext *c = &grku_self;
    __asm__("" : "+r"(c));
    return c;
}
#define GRKU_SETTING(n) (grku_context()->settings + (n))
#define GRKU_USED(n) (grku_context()->uses[n])

/* ---- viewfinder.indicator ------------------------------------------------- */

/* Icons are shared by viewfinder indicators and ADJ group children. TILE
   resolves to first_tile + the setting value, or first_tile with NO_SETTING.
   TONE resolves the committed CORE.TONE effect icon; first_tile is zero.
   Setting references use the same local/GRKU_USE form as layers. */
#define GRKU_ICON_TILE 1U
#define GRKU_ICON_TONE 2U
/* Since ABI 2.3, for a status_row indicator only: core live-view label
   first_tile + n for setting value n, or first_tile without a setting. The
   labels are the Framing ratios (1 to 7, by CORE.ASPECT), DATE (8), and the
   Date Imprint formats (9 to 13, by Date Imprint STYLE 1 to 5). */
#define GRKU_ICON_LABEL 3U
typedef struct {
    u32 size;
    u32 kind;
    u32 setting;
    u32 first_tile;
} GrkuIcon;

#define GRKU_INDICATOR_NATIVE_SLOT 1U
#define GRKU_INDICATOR_STATUS_ROW 2U
#define GRKU_SLOT_IMAGE_CONTROL 1U
#define GRKU_INDICATOR_CONDITIONS_MAX 4U
/* Since ABI 2.2. All conditions must match. A module's soft Off and the
   GRKU switch also hide its indicators. STATUS_ROW has slot 0, shows only
   on the full-information still viewfinder, and never previews ADJ values.
   NATIVE_SLOT replaces the still Image Control icon while active; otherwise
   the core retains the current native icon. Neither affects photo playback.
   At most six STATUS_ROW indicators fit; IMAGE_CONTROL has one registrant.
   The core owns placement, redraw, and removal of the previous drawing. */
typedef struct {
    u32 size;
    u32 placement;
    u32 slot;
    u32 condition_count;
    const GrkuCondition *conditions;
    const GrkuIcon *icon;
} GrkuIndicator;

/* ---- menu.page ------------------------------------------------------------ */

/* The menu languages, in this order: English, Simplified Chinese,
   Traditional Chinese, Japanese, Korean, Spanish (since ABI 2.8). Each text
   list of a module has `languages` entries for each text (GrkuModule): a
   module of an earlier ABI has 5, and the core shows its English text in a
   later language. */
#define GRKU_LANGUAGES 7U
/* A 40 x 40 tile in RGBA order. */
#define GRKU_TILE_BYTES 6400U

/* A row of a native settings page (GrkuPage.settings): a setting of this
   module (an index) or a used setting (GRKU_USE), its label, and the text
   of each of its values. A setting has at most GRKU_SETTING_ROW_VALUES
   values (since ABI 2.9; at most 8 before); a row with more than 8 lists
   them on a long value page. The first row is the page setting, with a
   value for each row of the page. The installer leaves out the row of an
   optional used setting that no module has. */
#define GRKU_SETTING_ROW_VALUES 64U
typedef struct {
    u32 size;
    u32 setting;
    const u16 *const *label;  /* GRKU_LANGUAGES */
    const u16 *const *values; /* values x GRKU_LANGUAGES */
} GrkuSettingRow;

/* A choice page: one row for each value of `setting` (see GRKU_USE),
   `rows` rows. OK on a row sets the value. The root row shows the summary and
   the tile of the value; row n shows tile n. Row 0 shows the core Off icon
   with GRKU_CHOICE_OFF_ROW, else the page `icon` if there is one.
   Each text is one UTF-16 string for each language.
   The installer rejects the module if `rows` is not the number of values.

   A page can also have 1 to GRKU_SETTING_ROWS rows of a native settings
   page, the first the page setting, also when the page setting is a used
   setting. Fn on the root row or on the page opens
   it when it has 2 rows or more. Each module also has a row in the GRKU
   section of the Customize tab of the native MENU, which opens the native
   settings page with an Enable row before its rows, or Enable and the row
   of the page setting for a page without settings rows;
   so MENU shows Enable and at most GRKU_SETTING_ROWS rows of a page. The row of a page of CORE.TONE
   opens Enable and the Fn adjustments of the committed effect.

   A page of CORE.TONE has GRKU_CHOICE_CORE_ROWS and only its title: the
   core gives its rows, the effects, with their names, icons, live-view
   preview, and Fn adjustments. The page shows only with effects. */
#define GRKU_PAGE_CHOICE 1U
/* ADJ opens the native settings directly. The title and tile 0 identify
   the entry. No summaries or labels are needed. The first settings row
   supplies setting and rows. MENU_ONLY hides a child from the ADJ root.
   Since ABI 2.1. */
#define GRKU_PAGE_SETTINGS 2U
/* An ADJ icon list: OK on a child opens the list of the values of its first
   setting, and Fn opens its native settings. Tile 0 is the root; child n
   uses tile n + 1 when it has no icon. Children are registered MENU_ONLY
   pages whose first setting has 2 to 64 values: 0 is Off, and the others
   turn the child on. */
#define GRKU_PAGE_GROUP 3U
#define GRKU_PAGE_MENU_ONLY 8U
#define GRKU_PAGE_CHILDREN 4U
#define GRKU_CHOICE_OFF_ROW 1U
#define GRKU_CHOICE_CORE_ROWS 2U
/* The settings page of the module in the GRKU section of MENU has an
   Options row: a list that turns each value of the page but Off on or off in
   ADJ, or each effect for a page of CORE.TONE. A value that is off does not
   show in ADJ, and Off of the value of the setting sets the setting to 0. A
   page of a setting with options has GRKU_CHOICE_OFF_ROW and at most 16
   values. */
#define GRKU_CHOICE_OPTIONS 4U
#define GRKU_SETTING_ROWS 9U
typedef struct GrkuPage {
    u32 size;
    u32 kind;
    u32 setting;
    u32 flags;
    const u16 *const *title;     /* GRKU_LANGUAGES */
    const u16 *const *summaries; /* values x GRKU_LANGUAGES */
    const u16 *const *labels;    /* values x GRKU_LANGUAGES */
    u32 rows;
    u32 setting_rows;            /* 0 to GRKU_SETTING_ROWS */
    const GrkuSettingRow *settings;
    /* Since ABI 2.1; read only for GROUP. Older 40-byte pages remain valid. */
    const struct GrkuPage *const *children;
    /* Since ABI 2.2; optional. For a GROUP child, its icon in the group
       and in its value list, also while its first setting is Off. For a
       CHOICE page without GRKU_CHOICE_OFF_ROW, the icon of row 0. */
    const GrkuIcon *icon;
    /* Since ABI 2.5; optional, CHOICE only. Fn on the row of value
       `fn_value` in ADJ sets `fn_setting` (see GRKU_USE) to its next value,
       and to 0 after the last one, and the live view shows the change at
       once. Fn on the other rows opens the settings as before. 0 for none:
       value 0 is Off. */
    u32 fn_value;
    u32 fn_setting;
    /* Since ABI 2.9; optional, CHOICE and SETTINGS pages of a setting of this
       module only. The order of the values of the page setting in ADJ and
       MENU: `rows` values, each once, or 0 for the order of the values. The
       value of a setting stays its number, so a value added last can show
       between others. */
    const u8 *order;
} GrkuPage;

/* ---- picture.plane -------------------------------------------------------- */

#ifndef GRKU_CORE_SURFACE
/* One YCbCr plane of a recorded picture, with its visible area. Luma rows are
   `pitch` bytes apart. Interleaved CbCr rows follow, one for every second
   luma row when `half` is set. */
typedef struct { u32 y, c, width, height, pitch, half, left, top, right, bottom; } Plane;
/* The planes of one encode: the main picture, the screennail, and the
   thumbnail, without duplicates. `mono` is set for a monochrome picture.
   `scratch` holds GRKU_PLANE_SCRATCH bytes for this call. The planes keep
   the landscape layout of the sensor in each posture of the camera; `turns`
   is the quarter turns clockwise that show the picture upright, as its EXIF
   Orientation does: 0 (Orientation 1), 1 (6), 2 (3), or 3 (8). The core
   reads `reserved_shot` for picture_shot (since ABI 2.1); a module does
   not use it, as it does not use `reserved`. */
typedef struct {
    Plane planes[4];
    u32 count;
    u32 reserved;
    u32 mono;
    u8 *scratch;
    u32 turns;
    u32 reserved_shot;
} PictureSet;
/* The address of the chroma row of luma row y. */
static inline u32 chroma_row(const Plane *p, u32 y) { return p->c + (p->half ? y >> 1 : y) * p->pitch; }
#endif
#define GRKU_PLANE_SCRATCH 141376U
/* The bytes at an address of a plane. A host test maps the addresses to its
   own buffers. */
#ifndef GRKU_BYTES
#define GRKU_BYTES(address) ((volatile u8 *)(address))
#endif

/* A filter of the planes of each recorded picture. The core calls `apply`
   with the value of `setting` (see GRKU_USE) for each recorded picture, and
   does not call it while the value is 0. Filters run in ascending `stage`,
   after the color of the effect: */
#define GRKU_STAGE_FRAME 20U /* frames over the picture */
#define GRKU_STAGE_MARK 30U  /* marks over the picture, such as the date */
typedef struct {
    u32 size;
    u32 stage;
    u32 setting;
    void (*apply)(PictureSet *set, u32 value);
} GrkuPlaneFilter;

/* The local time: u16 year, then u8 month, day, hour, minute, and second. */
typedef struct { u16 year; u8 month, day, hour, minute, second, reserved; } GrkuDateTime;
void local_time(GrkuDateTime *out);
/* n / d, rounded down, for d > 0. The core exports no compiler helper for
   division, so a module divides by a variable only through this function. */
u32 divide(u32 n, u32 d);
/* The white of the effect of a recorded picture: the R, G, B levels (0-255)
   that its brightest light reaches, input 255 of the effect's curves after
   its post matrix. It is 255 each without an effect. A color effect ends
   below 255, so a filter that looks for clipped light compares levels with
   this white. The Fn adjustments are not in it. Since ABI 2.1. */
void picture_white(const PictureSet *set, u8 white[3]);
/* The shooting data of a recorded picture, as the camera records it in the
   EXIF of the picture. Set `size` to sizeof(GrkuShot) before the call:
   picture_shot fills the fields of that size that the core knows, sets
   `size` to the bytes it filled, and sets `known` to the GRKU_SHOT_* bits of
   the fields that hold a value. A `size` below 8 (no room for `size` and
   `known`) gets nothing. A later ABI adds fields at the end, so a module
   built with this header keeps working. Since ABI 2.1.
   The exposure is in APEX values in 1/256 EV, as the camera computed them.
   f_number, iso, and exposure_us come from them; the EXIF shows the
   nominal value of the nearest third of a stop (f/5.6 for f/5.66, ISO 2500
   for 2780). In a RAW development the data are those of the DNG.
   scene_ev is the exposure value at ISO 100, the light of the scene: about
   12 to 15 in sunlight, 8 to 11 indoors or at dusk, and 3 to 7 on a lit
   street at night. */
#define GRKU_SHOT_EXPOSURE 0x01U     /* av to iso */
#define GRKU_SHOT_COMPENSATION 0x02U /* compensation */
#define GRKU_SHOT_FOCAL 0x04U        /* focal, focal_35mm */
#define GRKU_SHOT_TAKEN 0x08U        /* taken */
#define GRKU_SHOT_FLASH 0x10U        /* flash */
#define GRKU_SHOT_PROGRAM 0x20U      /* program */
#define GRKU_SHOT_METERING 0x40U     /* metering */
typedef struct {
    u32 size;
    u32 known;
    s32 av;           /* Av: the f-number is 2^(Av / 2) */
    s32 tv;           /* Tv: the exposure time is 2^-Tv s */
    s32 sv;           /* Sv: the ISO speed is 3.125 x 2^Sv (ISO 100 is 5) */
    s32 scene_ev;     /* Av + Tv - Sv + 5 */
    s32 compensation; /* the exposure compensation, 1/256 EV */
    u32 exposure_us;  /* the exposure time in microseconds, also of a bulb or time exposure */
    u16 f_number;     /* times 10 */
    u16 iso;
    u16 focal;        /* the focal length in 1/10 mm */
    u16 focal_35mm;   /* in mm, as on 35 mm film */
    u8 program;       /* EXIF ExposureProgram */
    u8 metering;      /* EXIF MeteringMode */
    u16 flash;        /* EXIF Flash */
    GrkuDateTime taken; /* the capture time, as EXIF DateTimeOriginal */
} GrkuShot;
void picture_shot(const PictureSet *set, GrkuShot *shot);
/* The film of the effect of a recorded picture, for a filter that draws what
   the film would, such as grain: GRKU_FILM_KNOWN, the GRKU_FILM_* bits,
   and the exposure index of the film (GRKU_FILM_ISO). It is 0 while Follow
   Film is Off, without an effect, and for an effect without a film. Since
   ABI 2.12 (GRKit 2.10). */
#define GRKU_FILM_POSITIVE 1U          /* a slide film, scanned directly; else a negative printed on paper */
#define GRKU_FILM_CINE 2U              /* a motion picture film; else a still film */
#define GRKU_FILM_WEAK_ANTIHALATION 4U /* a weak anti-halation layer */
#define GRKU_FILM_KNOWN 0x80U
#define GRKU_FILM_ISO(film) ((film) >> 16)
u32 picture_film(const PictureSet *set);

/* ---- events --------------------------------------------------------------

   A module subscribes to events with one GrkuSubscriber (GRKU_POINT_EVENT,
   `[events]` in module.toml). The core calls `handle` in the App task, the
   task of the camera UI, so the handler can call the timer and UI services:

     GRKU_EVENT_SYSTEM_READY     once after each start, when the shooting
                                  screen first shows GRKU. a and b are 0.
     GRKU_EVENT_SETTING_CHANGED  after a setting or a capability changes in
                                  the GRKU menu or through setting_set: a is
                                  the handle, b the new value.

   A handler returns at once. A setting_set in a handler does not send a
   second SETTING_CHANGED. */
#define GRKU_EVENT_SYSTEM_READY 1U
#define GRKU_EVENT_SETTING_CHANGED 2U
typedef struct {
    u32 size;
    u32 events; /* GRKU_EVENT_* bits */
    void (*handle)(u32 event, u32 a, u32 b);
} GrkuSubscriber;

/* ---- timer ---------------------------------------------------------------

   timer_start calls `fire(arg)` once, `ms` milliseconds later, in the App
   task. It returns a timer, or 0 when no timer is free (GRKU_TIMERS for all
   modules). timer_cancel stops a timer that has not fired. Call both only in
   the App task: in an event handler, a timer callback, or a UI callback. */
#define GRKU_TIMERS 8U
u32 timer_start(u32 ms, void (*fire)(u32 arg), u32 arg);
void timer_cancel(u32 timer);

/* ---- UI -----------------------------------------------------------------

   The core shows the native message box of the camera on the GRKU page of
   ADJ, so a module looks like the native camera. A text is one string for
   each menu language (GRKU_LANGUAGES), as the texts of a page. The UI
   shows only while the GRKU page of ADJ is open, and one box at a time: a
   call returns 1 when the box shows, else 0. ADJ exit closes the box
   without a callback. Call these in the App task.

     ui_toast           a panel that closes after `ms` milliseconds.
     ui_message         a message. OK or MENU closes it and calls done(arg).
     ui_confirm         Execute and Cancel, the cursor on Cancel. OK calls
                        done(1, arg) for Execute, else done(0, arg). MENU
                        calls done(0, arg).
     ui_progress_open   a message with a progress bar at 0 %. The box takes
                        the keys until ui_progress_close.
     ui_progress_set    the bar, 0 to 100 %.
     ui_progress_close  closes the bar. With a text, it shows the text for
                        1.5 s, else it closes the box. */
typedef const u16 *const *GrkuText;
u32 ui_toast(GrkuText text, u32 ms);
u32 ui_message(GrkuText text, void (*done)(u32 arg), u32 arg);
u32 ui_confirm(GrkuText text, void (*done)(u32 executed, u32 arg), u32 arg);
u32 ui_progress_open(GrkuText text);
void ui_progress_set(u32 percent);
void ui_progress_close(GrkuText text);
/* ui_slider shows a message with the native slider for a value from min to
   max. Up and Down move it by one, Left and Right by a tenth of the range,
   and each move calls changed(value, arg), for example to preview the value.
   OK calls done(1, value, arg), MENU done(0, the value at the start, arg).
   changed and done can be 0. It returns 0 when max <= min, max - min is
   more than 65535, or value is out of the range, and as the other boxes. */
u32 ui_slider(GrkuText text, u32 min, u32 max, u32 value, void (*changed)(u32 value, u32 arg),
              void (*done)(u32 committed, u32 value, u32 arg), u32 arg);

/* ui_open_native opens a native screen of the camera from the GRKU page,
   after the current event. MENU on the screen returns to ADJ, which opens
   the GRKU page that was open, and then the core calls back(arg) (back
   can be 0). It returns 1 when the screen will open, else 0: an unknown
   screen, the GRKU page is not open, a confirm or a message shows, or a
   screen already waits to open. The same rules as for the boxes apply. */
#define GRKU_NATIVE_WHITE_BALANCE 1U /* the white balance list (still) */
#define GRKU_NATIVE_LCD 2U           /* the LCD settings */
u32 ui_open_native(u32 screen, void (*back)(u32 arg), u32 arg);

/* ---- descriptor ----------------------------------------------------------- */

#define GRKU_POINT_OVERLAY_LAYER 1U
#define GRKU_POINT_MENU_PAGE 2U
#define GRKU_POINT_PICTURE_PLANE 3U
#define GRKU_POINT_EVENT 4U
#define GRKU_POINT_VIEWFINDER_INDICATOR 5U

typedef struct {
    u32 point;
    const void *impl;
} GrkuRegistration;

typedef struct {
    u32 size;
    u32 abi;
    const GrkuRegistration *registrations;
    u32 registration_count;
    const GrkuSetting *settings;
    u32 setting_count;
    /* Full names of settings of other modules or of the core, MODULE.KEY.
       A name that starts with '?' is optional. Only public settings. */
    const char *const *uses;
    u32 use_count;
    /* The artwork tiles of the module, GRKU_TILE_BYTES each. Since ABI 2.3,
       `grku module build` puts them after the module file, where INSTALL
       copies them to the icons without loading them as code: then `tiles`
       is 0 and `tile_count` gives their number. Tiles in the code still
       work. */
    const u8 *tiles;
    u32 tile_count;
    /* Since ABI 2.4: GRKU_MODULE_COLOR_ONLY, or 0. A 40-byte descriptor of
       an earlier ABI has no flags. */
    u32 flags;
    /* Since ABI 2.8: the number of languages of each text of the module,
       from 5 to GRKU_LANGUAGES: GRKU_LANGUAGES for a module of this
       header. A descriptor of an earlier ABI has none, and its texts have
       5 languages. */
    u32 languages;
} GrkuModule;

/* The module loads only on a camera with a color sensor. On GR IV
   Monochrome the installer does not load it, and the GRKU section of MENU
   does not list it. */
#define GRKU_MODULE_COLOR_ONLY 1U

/* The descriptor of this module. */
extern const GrkuModule grku_module;

#define GRKU_COUNT(array) (sizeof(array) / sizeof((array)[0]))

/* Define the descriptor of the module by hand. A module with a module.toml
   gets it from `grku module build`. Pass 0 and 0 for no settings, no used
   settings, or no tiles. */
#define GRKU_MODULE(registrations, settings, setting_count, uses, use_count, tiles, tile_count) \
    __attribute__((used)) const GrkuModule grku_module = { \
        sizeof(GrkuModule), GRKU_ABI, (registrations), GRKU_COUNT(registrations), \
        (settings), (setting_count), (uses), (use_count), (tiles), (tile_count), 0, GRKU_LANGUAGES }

#endif
