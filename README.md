# omarchy-xbox-macro

Virtual Xbox 360 controller + keyboard-triggered macro sequences for
**Xbox Cloud Gaming in Chromium**, built for Helldivers 2 stratagems on
[Omarchy](https://omarchy.org) (Arch + Hyprland + Wayland).

Press `1` → the daemon holds `LB`, taps `↑→↓↑` on the d-pad, releases.
Napalm strike called, without memorising a single code.

## Install

### Quick install

```bash
git clone https://github.com/abort-retry-ignore/omarchy-xbox-macro.git
cd omarchy-xbox-macro
./install.sh
```

That is the whole thing. The script installs `python-evdev` if missing, loads
and persists the `uinput`/`joydev` modules, installs the udev rules, writes the
config and systemd unit, hides any physical pad from the browser, starts the
daemon and finishes by running `doctor`. It asks before each privileged step,
prompts for sudo once, and is safe to re-run — it never overwrites an existing
config.

```
./install.sh --yes           # accept every default, no prompts
./install.sh --no-grant      # skip the udev rules
./install.sh --no-hide       # leave physical pads visible to the browser
./install.sh --no-enable     # do not start at login
./install.sh --uninstall     # undo everything (keeps your config)
```

A finished run ends with:

```
==> Verifying
permissions
  [ok] /dev/uinput writable
  [ok] joydev module loaded
config
  [ok] [hotkeys] has bindings  11 bound
  [ok] keyboards readable  Logitech G915 TKL ...
backlight
  [ok] kbd backlight writable
       stop_timeout=0s
gamepads
       /dev/input/js0  physical hidden   Microsoft Xbox Series S|X Controller
       /dev/input/js1  virtual  VISIBLE  Microsoft X-Box 360 pad
  [ok] browser sees exactly one gamepad
daemon
  [ok] running

all good

Ready. Open xbox.com/play in Chromium, click the page, then run:
    hd2-macro wake
```

### Requirements

- `python-evdev`
- the `joydev` and `uinput` kernel modules
- write access to `/dev/uinput`

`install.sh` handles all three. On a desktop that already has Steam or
`logitech-udev-rules` installed, the last one works out of the box — those
packages ship a udev rule tagging `uinput` with `uaccess`, so logind grants
your active session an ACL. **A clean machine has no such rule and
`/dev/uinput` stays root-only**, which makes the daemon fail to start.

Joysticks are different: udev tags those with `uaccess` as standard, which is
how the passthrough grab runs unprivileged everywhere.

### Doing it by hand

If you would rather not run a script, `install.sh` is only wrapping these:

```bash
sudo pacman -S --needed python-evdev
./hd2-macro install     # config + ~/.local/bin symlink + systemd user unit
hd2-macro grant         # udev rules: /dev/uinput + keyboard event nodes + kbd backlight
hd2-macro hide          # keep a physical pad out of the browser's gamepad list
hd2-macro on
systemctl --user enable hd2-macro
hd2-macro doctor
```

`grant` and `hide` each need `sudo` once and are reversible with `hd2-macro
revoke` / `hd2-macro unhide`. Skip `grant` if you only trigger macros from
`pad:` buttons or Hyprland binds; skip `hide` if you have no physical
controller. `doctor` tells you which you actually need. The installer also
offers the original Nimbus's raw-input rule (see [SteelSeries Nimbus](#steelseries-nimbus)).

### Other distros

Nothing here is Omarchy-specific except the notification glyphs and the
Hyprland focus gate, both optional. You need `python-evdev`, the `joydev`
kernel module, and write access to `/dev/uinput`. On any systemd/logind desktop
`hd2-macro grant` handles that last one by tagging `uinput` for `uaccess`, so
the ACL follows whoever is logged in at the seat. If `doctor` still reports it
unwritable afterwards, check `loginctl` shows your session as `Active=yes` — an
ssh-only session never gets a uaccess ACL.

## Turning it on and off

```bash
hd2-macro on          # start          (systemctl --user start hd2-macro)
hd2-macro off         # stop, pad disappears
hd2-macro toggle      # flip
hd2-macro status
systemctl --user enable hd2-macro     # start at login
```

While it runs, `ALT+SHIFT+M` (or `hd2-macro disarm`) suspends the hotkeys while
keeping the pad connected — handy when you tab out to type:

```bash
hd2-macro disarm      # ignore hotkeys
hd2-macro arm
hd2-macro panic       # release every button right now
```

Each of those raises an Omarchy notification, so you always know which mode
you're in without checking a terminal:

| | | |
|---|---|---|
| 󰖺 | **Macros armed** | 10 hotkeys live |
| 󰖻 | **Macros disarmed** | Keyboard back to normal |
| 󰜺 | **Panic** | All buttons released |

They go through `omarchy notification send` (falling back to `notify-send`
elsewhere) and reuse a single notification id, so toggling updates one toast
instead of stacking a new one each time. Configure or silence them:

```toml
[notify]
enabled    = true
timeout_ms = 1800

[notify.glyphs]             # any Nerd Font glyph
armed    = "\U000F05BA"     # nf-md-microsoft_xbox_controller
disarmed = "\U000F05BB"     # nf-md-microsoft_xbox_controller_off
panic    = "\U000F073A"     # nf-md-cancel
```

## Keyboard backlight

While macros are armed, the daemon also holds the keyboard backlight on.
Dell firmware switches the light off `stop_timeout` (10s here) after the last
keyboard or touchpad event — and while you are on the pad there are none, so
the light goes dark mid-match. Armed, the daemon pins `stop_timeout` high
(`pin`, default 12h — this firmware rejects 0 = "never", and 12h outlasts any
match); on disarm, `hd2-macro off` or a daemon stop it restores exactly the
value and level it found.

```toml
[backlight]
enabled = true
led     = "dell::kbd_backlight"  # /sys/class/leds/<name>
level   = 1                      # brightness held while armed; null = leave as set
pin     = "12h"                  # timeout while armed; s/m/h/d units
```

Writing those sysfs files needs one extra one-time privilege, folded into
`grant`: it also chowns the LED's `brightness` and `stop_timeout` files to
your user at boot (sysfs has no `/dev` node, so uaccess does not apply
there). Until then every arm just logs a permission error and the light
behaves as before. `doctor` reports the state.

One benign residue: if the daemon is killed mid-game, the timeout stays
pinned until the next arm/disarm cycle or a reboot — and even then it is a
12h timer, not "forever". A light left on is the whole extent of the damage.

## Using it with xCloud

1. `hd2-macro on`
2. Open `https://www.xbox.com/play` in Chromium and start Helldivers 2.
3. **Click the page, then run `hd2-macro wake`** (or press any real gamepad
   button). Browsers only expose a gamepad to a page after input arrives while
   that page is focused — until then `navigator.getGamepads()` is empty and
   xCloud shows no controller.
4. Check it's seen: visit `chrome://device-log` or
   [hardwaretester.com/gamepad](https://hardwaretester.com/gamepad) — it should
   read `Xbox 360 Controller (STANDARD GAMEPAD Vendor: 045e Product: 028e)`.
5. Press your hotkeys with the game focused.

If xCloud stops responding to macros mid-session, `hd2-macro panic` then
`hd2-macro wake`.

## Configuration

Everything lives in `~/.config/hd2-macro/config.toml`. Save it and the daemon
picks the changes up within a few seconds:

```bash
hd2-macro list        # show what the 0-9 keys are bound to
```

### Picking keys 0-9 in a window

`gui/` is a small Rust program (egui) that shows the keys `0`-`9`, each with a
dropdown of every stratagem, macro and special target (`toggle`, `panic`,
`wake`) from your own config. Pick, press **Save** (or Ctrl+S), and it writes
the digit entries under `[hotkeys]` and tells the running daemon to reload, so
the change is live at once.

```bash
gui/install.sh            # binary -> ~/.local/bin, "HD2 Macro Hotkeys" -> the app launcher
hd2-macro-gui             # or just run it
```

`install.sh` runs this for you. A prebuilt x86_64 binary is committed in
`gui/bin/`, so no Rust toolchain is needed; on another CPU it builds from source.
After changing the code, `gui/install.sh --build` rebuilds, refreshes
`gui/bin/` and reinstalls. `gui/install.sh --uninstall` removes it.

It only touches the ten digit entries. Comments, ordering, chords like
`ALT+SHIFT+M` and every other table are left as they were, and the file is
replaced atomically. If you edit the file elsewhere while the window is open,
Save re-reads it first so those edits are kept; **Reload file** pulls them into
the window. Set `XDG_CONFIG_HOME` to point it at a different config. If the
daemon is not running, the file is still saved and used on the next start.

### Editing the config

The daemon watches `~/.config/hd2-macro/config.toml` and picks up changes
within about three seconds — no restart needed. Save the file and the new
hotkeys, timings, stratagem codes and macros are live.

A bad edit is never applied. Invalid TOML, or a hotkey naming a key that does
not exist, is rejected wholesale and the daemon keeps running on the last good
config:

```
[hd2-macro] config reload REJECTED, keeping the running one: Expected '=' after a key in a key/value pair (at line 304, column 6)
[hd2-macro] config reload REJECTED, keeping the running one: unknown key 'NOSUCHKEY' (evdev KEY_* name, e.g. F13, KP1)
```

You also get a `Config error` notification, so a typo mid-session is obvious
rather than silent. To force a reload immediately:

```bash
hd2-macro reload
```

The one exception is the `[pad]` table — changing the virtual controller's
identity means recreating the uinput device, which needs
`systemctl --user restart hd2-macro`. The daemon logs a reminder if you edit it.

### Hotkeys

```toml
[hotkeys]
1 = "reinforce"                 # a [stratagems] entry
2 = "resupply"
3 = "strat:URDDD"               # a literal code, no entry needed
4 = "macro:turtle_up"           # a [macros.*] block
5 = "press:A 300"               # hold A for 300ms

"ALT+SHIFT+M" = "toggle"        # arm/disarm every other hotkey
"ALT+SHIFT+P" = "panic"         # release every button
"pad:RECORD"  = "panic"         # Xbox share button
```

The shipped config maps the whole digit row `1`–`0` to ten stratagems. Swap the
names for your loadout.

**Keys** are evdev `KEY_*` names minus the prefix, optionally with `CTRL`,
`ALT`, `SHIFT` or `SUPER` joined by `+`. Don't guess — press the key and let it
tell you:

```bash
hd2-macro keys      # prints the config-ready name of whatever you press
```

Matching is **exact**, so bindings can't shadow each other: `1` fires on a bare
`1` only, never on `Shift+1` or `Ctrl+1`. The daemon doesn't grab the keyboard,
so keys still reach the focused app and typing works normally.

`ALT+SHIFT+M` toggles all the other hotkeys off and on without stopping the
daemon or disconnecting the pad. It's deliberately conflict-free: Hyprland only
binds `M` with SUPER held (`SUPER+SHIFT+M`, `SUPER+SHIFT+ALT+M`), and
Chromium's `Alt+Shift+<letter>` accelerators cover I B A R T C P X Z W — not M
(checked in `chrome/browser/ui/accelerator_table.cc`).

**Keyboard hotkeys need read access to keyboards.** udev grants `uaccess` ACLs
on joysticks but not keyboards, so one of:

```bash
hd2-macro grant                 # recommended: takes effect immediately
sudo usermod -aG input $USER    # traditional: needs a full logout
```

`grant` installs a udev rule extending the same `uaccess` tagging udev already
applies to joysticks. It's both more convenient and tighter than the group: the
ACL is granted only to whoever is physically logged in at the seat and is
released on logout, whereas `input` group membership applies to every session
including SSH. Undo with `hd2-macro revoke`.

Either way, any program running as you can then read all keyboard input — worth
knowing before enabling it. Two alternatives that need no privileges at all:
`pad:` buttons (routed through the passthrough grab you already have, and
consumed rather than forwarded to the game), or Hyprland binds calling
`hd2-macro run <name>`.

### Scoping hotkeys to the game

By default hotkeys fire whenever the daemon is running, in any window. To
restrict them to the xCloud tab, match on the focused window's class or title
(Hyprland only — the daemon watches `.socket2.sock`):

```toml
[focus]
only_when = ["xbox.com"]
```

### Timing

xCloud samples the pad at ~60Hz and ships input over the network, so presses
shorter than roughly 60ms get dropped. Defaults are deliberately relaxed:

```toml
[timing]
press_ms = 80     # hold per press
gap_ms   = 60     # pause between presses
speed    = 1.0    # global multiplier; 0.7 when your connection is bad
```

Misfiring stratagems? Lower `speed` to `0.7` first — it stretches every
duration at once.

### The stratagem routine

```
hold LB → wait pre_ms → tap the code → wait post_ms → release LB → throw
```

```toml
[stratagem]
hold_button = "LB"      # stratagem button on an Xbox pad
hold_mode   = "hold"    # "hold" while entering, or "tap" to open the menu
pre_ms      = 250       # after opening the menu, before the first direction
post_ms     = 200       # after the last direction, before releasing

throw_button   = "RT"   # HD2 Fire — without this the diver just holds the beacon
throw_delay_ms = 300
throw_ms       = 120
```

**The padding either side is not cosmetic**, and the two ends fail differently.

`pre_ms` guards the start. The D-pad is only the stratagem keypad *while the
menu is open*; outside it HD2 binds:

| D-pad | outside the stratagem menu |
|---|---|
| Up | Quick Stim |
| Right | **Grenade** |
| Down | Use Backpack Function |
| Left | Emote / spectate |

A direction landing before the menu has opened comes out as a weapon action.

`post_ms` guards the end, and wants to be **small**. HD2 closes the stratagem
menu the moment a valid code lands and the diver draws the beacon. A hold
button still down after that re-opens the menu, and releasing it with an empty
code buffer stows the beacon you just drew — the diver *"selects the orb, then
switches back to rifle"*. It is measured from the final direction's release,
with no trailing gap, so the default 80ms puts LB up ~159ms after the
completing press.

Tune either end live, without editing the config or restarting:

```bash
hd2-macro run reinforce --post 40      # release LB sooner
hd2-macro run reinforce --pre 400      # give the menu longer to open
hd2-macro run reinforce --speed 0.5    # stretch everything, to watch it happen
```

If it works slowed down, it is timing — lower `timing.speed` or raise
`pre_ms`/`post_ms`. If it still misbehaves, the code itself is wrong.

### Macro DSL

```toml
[macros.turtle_up]
steps = [
  "strat DURRU",    # machine gun sentry
  "wait 600",
  "strat DLUR",     # minefield
  "wait 600",
  "strat DDLRLR",   # shield relay
]
```

| step | meaning |
|---|---|
| `press <CTL> [ms]` | tap a control (default `timing.press_ms`) |
| `down <CTL>` / `up <CTL>` | hold / release |
| `wait <ms>` | pause |
| `code <UDLR…>` | d-pad sequence only |
| `strat <UDLR…\|name>` | full routine: hold, code, release |
| `axis <LT\|RT> <0-255> [ms]` | analogue trigger |
| `stick <L\|R> <x> <y> [ms]` | `-1.0 … 1.0` |
| `repeat <n> <step…>` | loop |
| `neutral` | release everything |

Controls: `A B X Y LB RB LT RT BACK START GUIDE LS RS UP DOWN LEFT RIGHT`.

Firing a macro cancels whichever one is still running, and every macro ends by
returning the pad to neutral — a crashed or killed daemon can never leave a
button stuck down.

## Why a fake Xbox 360 pad?

xbox.com/play only accepts a controller that Chromium maps to the W3C
**"standard" gamepad mapping**. On Linux, Chromium selects that mapping from the
device's USB vendor/product ID, reads state from the legacy `/dev/input/jsN`
node, and ignores anything it doesn't recognise.

So generic virtual-input tools don't work here:

| tool | why not |
|---|---|
| `input-remapper` | emits a device named after itself → no standard mapping → xCloud ignores it |
| `evsieve` | same, plus no timed macro sequences |
| AntiMicroX / antimicro | maps gamepad → keyboard, the opposite direction |
| `wtype` / `ydotool` | keyboard/mouse only; xCloud wants gamepad input |

`hd2-macro` creates a uinput device with `045e:028e` and the exact capability
set of the kernel `xpad` driver, in the same order — so the resulting `jsN`
axis/button numbering is byte-identical to a real wired Xbox 360 controller.
Chromium can't tell the difference.

## Only one controller

If you also play with a real pad, the browser would see two gamepads (yours and
the virtual one) and xCloud gets confused about which to use. Two mechanisms
keep it at exactly one:

**1. Passthrough (on by default).** The daemon takes an exclusive `EVIOCGRAB`
on your real controller and re-emits every button, stick and trigger through
the virtual pad, rescaling axis ranges as needed (Xbox Series X|S triggers are
0–1023, an Xbox 360's are 0–255). A grab is *device-wide* in the kernel — not
just the evdev node — so the real pad's own `jsN` node goes completely silent:

```
ungrabbed -> joydev saw 2 events
GRABBED   -> joydev saw 0 events
ungrabbed -> joydev saw 2 events
```

Every matching controller is grabbed, including hot-plugged Xbox and Nimbus
pads. They share one virtual pad: buttons are combined, and the greatest
stick/trigger deflection wins. An idle pad cannot cancel the pad in use;
disconnecting a pad clears its held controls. Each controller takes the first
matching `[[passthrough.profile]]` (name fragment or `vid:pid`); controllers
without a profile use `[passthrough]` defaults.

You keep playing normally; macros are merged into the same stream. A macro
overrides a control only while it holds it, then falls back to whatever you're
physically pressing, so it can never eat a button out from under you.

**2. `hd2-macro hide` (one-off, needs sudo).** The grabbed pad is silent but its
`jsN` node still exists, and Chromium lists connected-but-idle gamepads. This
installs `/etc/udev/rules.d/72-hd2-macro-hide.rules`, which drops the `uaccess`
tag and sets `MODE="0600"` on that pad's **joydev node only** — Chromium can no
longer open it, so it vanishes from the gamepad list, while the evdev node stays
readable so hd2-macro can still grab and forward it.

```bash
hd2-macro devices     # what the browser can actually see
hd2-macro hide        # hide every connected physical pad's js node, including Bluetooth
hd2-macro hide Xbox   # or just one, by name fragment or vid:pid; preserves earlier hides
hd2-macro unhide      # undo
```

```
node            vid:pid     kind      browser   name
/dev/input/js0  045e:0b12   physical  hidden    Microsoft Xbox Series S|X Controller
/dev/input/js1  045e:028e   virtual   VISIBLE   Microsoft X-Box 360 pad

the browser would see 1 gamepad(s)
```

If you have no real controller, neither applies — set `passthrough.enabled =
false` and skip `hide`.

## SteelSeries Nimbus

The **original Bluetooth Nimbus (`0111:1420`)**, not Nimbus+ or Nimbus Cloud,
needs the per-controller profile in `config.example.toml`. Another machine that
also uses this pad needs two steps there — `git pull` in its clone, then a
re-run of `./install.sh` (safe, keeps the config) — which offers the udev rule
and restarts the daemon. The config profile itself arrives via that machine's
dotfiles sync; the **code must be pulled first**, older versions ignore
`profile` blocks and would leave its sticks and buttons mismatched. It inverts
both stick Y axes, moves Z/RZ to the right stick, and maps its unusual HID button
numbering to Xbox controls. The Menu button serves as **View/Back** (two boxes,
browser **B8**), rather than Menu/Start (three lines, B9). This model has no
clickable sticks or separate Start/Guide buttons. The profile emulates stick
clicks and Menu/Start using controller-button combinations:

| Physical input | Virtual Xbox control |
|---|---|
| Press and release Menu alone | View/Back (B8) |
| Hold Menu, then press/hold LB | Left-stick click / L3 (B10) |
| Hold Menu, then press/hold RB | Right-stick click / R3 (B11) |
| Hold Menu, then press/hold Y | Menu/Start — three lines (B9) |

Hold **Menu first**. The emulated button remains held while both inputs are
held; releasing either releases it. Both bumpers can be combined with Menu
at once. Neither View/Back nor the ordinary LB/RB/Y action is sent during a
combination. If Menu releases first, the combined button stays suppressed
until you release it, so it cannot accidentally fire its ordinary action.
LB, RB and Y still work normally without Menu.

Menu alone is deferred until **release**, then sent as an 80 ms tap (configurable
with `pulse_ms` under `[passthrough.profile.chords]`). Pressing LB/RB/Y before
Menu can already have sent its ordinary press; Menu then substitutes the
emulated button and releases the ordinary one. These are per-controller **passthrough**
bindings, not macros, so they work while macros are disarmed. Xbox controllers
without this profile keep their ordinary buttons and real stick clicks.

Its 17-byte HID report carries pressure-sensitive D-pad directions in bytes
0–3 (up/right/down/left), eight buttons in bytes 4–11, Menu in byte 12, and
sticks in bytes 13–16. Linux hid-generic loses the D-pad state and reduces
triggers to digital key events. `raw = "nimbus"` reads the same controller's
hidraw node for the D-pad and full **0–255 LT/RT pressure** (bytes 10/11).
Buttons, sticks and pad hotkeys still use the working evdev mappings. Raw
D-pad input supports diagonals; opposing directions cancel.

Allow the active local session to read **only this model's** raw device once
(run from the project directory):

```bash
sudo install -m 644 70-hd2-macro-nimbus.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules
sudo udevadm trigger --subsystem-match=hidraw --action=change
sudo udevadm settle
```

The running daemon retries raw access every three seconds, handles reconnects
and changing hidraw node numbers, and keeps it working while macros are
**disarmed**. `hd2-macro status` shows `raw=/dev/hidrawN`; the log says
`D-pad and analog LT/RT active`. Without permission, buttons/sticks still work
and triggers fall back to digital, but the D-pad remains unavailable. Xbox
controllers use evdev unchanged and need no new permission.

To remove the raw-device permission, remove
`/etc/udev/rules.d/70-hd2-macro-nimbus.rules`, repeat the udev commands, and
restart the daemon (already-open descriptors retain access). To hide the
silent physical gamepad from Chromium as well, run `hd2-macro hide Nimbus`.

Regression tests need no controllers, root privileges or uinput device:

```bash
python3 -m unittest discover -s tests -v
```

## One keypress, one macro

A single physical keypress can surface on **several** event nodes at once --
one Logitech Unifying/Lightspeed receiver here exposes three that all carry the
digit row:

```
!! same hardware usb-0000:0a:00.0-3:
     /dev/input/event4   Logitech K540/K545
     /dev/input/event9   Logitech K540/K545
     /dev/input/event10  Logitech MX Master 3
```

Every duplicate used to re-trigger the macro, and each re-trigger *cancelled*
the one in flight -- which releases the stratagem hold button and presses it
again. HD2 reads that second press as a cancel and stows the beacon you just
drew, so a stratagem would be selected and then instantly lost. Two defaults
prevent it:

```toml
[timing]
debounce_ms = 300      # ignore repeat triggers of the same macro
on_busy     = "ignore" # never cancel and restart a macro mid-sequence
```

Set `on_busy = "restart"` only if you want a new macro to interrupt a running
one, and accept that it will cancel a stratagem in progress.

## Stratagem codes

`config.example.toml` ships every code from
<https://helldivers.wiki.gg/wiki/Stratagems>, grouped like that page.
**Verify them against your loadout** — Arrowhead adjusts codes between patches,
and you only need the ones you actually bring.

## Troubleshooting

```bash
hd2-macro doctor                      # permissions, joydev, config, hotkeys
journalctl --user -u hd2-macro -f     # live log
hd2-macro daemon                      # run in the foreground instead
```

| symptom | fix |
|---|---|
| no gamepad on the page | focus the tab, `hd2-macro wake` |
| xCloud sees two controllers | `hd2-macro devices`, then `hd2-macro hide` |
| real controller stops working | that's the grab — it's being forwarded; check `hd2-macro status` shows `passthrough=<name>` |
| hotkeys do nothing | `hd2-macro status` — if `armed=False`, press `ALT+SHIFT+M` |
| keyboard light goes dark while playing | `hd2-macro grant` (chowns the backlight sysfs files), then `hd2-macro reload` |
| `/dev/uinput` not writable | `hd2-macro grant`, or just re-run `./install.sh` |
| daemon crash-loops on `UInputError` | same thing: `hd2-macro grant`, then `hd2-macro on` |
| hotkeys listed but nothing fires | `hd2-macro doctor` — check `[hotkeys] has bindings` |
| no keyboards listed by `doctor` | `hd2-macro grant` (or `sudo usermod -aG input $USER` + re-login) |
| keyboard plugged in mid-session | give it a few seconds; the daemon rescans every 3s |
| don't know a key's name | `hd2-macro keys` |
| macros half-register | lower `timing.speed` to `0.7`, raise `press_ms` |
| character reverts to rifle / throws a grenade or stim after a stratagem | a d-pad input leaked outside the menu \| macros half-register | lower `timing.speed` to `0.7`, raise `press_ms` |mdash; raise `pre_ms` and `post_ms` |
| want it thrown automatically | set `throw_button = "RT"` (off by default, so the orb stays in hand) |

No rumble: the virtual pad doesn't advertise force feedback, because
forwarding `UI_FF_UPLOAD` requests back to the real pad isn't implemented.

## License

MIT
