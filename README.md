# Hale Merkezi

The one window for the system itself: whether everything is fine, which desktop it wears, which version runs and
which comes next, what the assistant may do, what was done to the computer, and a report for a problem.
Everything about hardware and apps is in Plasma's own settings and in Discover.

    hale-center [status | updates | look | memo | history | help]

It changes nothing by itself. Requests go to `haled` over the system bus, which asks the person on the
approval screen where the rules say so; what the assistant does comes from `hale-session` on the session
bus. Both are described in `CONTRACTS.md` of [core](https://github.com/HaleLinux/core). When one of
them is missing, the page says so and the rest keeps working.

The window arranges itself like the desktop it is on (`Env::style` of the toolkit): with a list of words at the left and
the buttons at the foot on the first desktop of Hale, and with a rail, cards and the buttons beside the answer on Tan, Ada
and Pano.

The page Memo also shows who answers. When Memo knows other assistants, the person chooses between them there; one that is not
ready is first taken to the place where it is signed in or installed. Memo stays connected behind all of them, and the
levels of the page are the same for each.

The first page, Durum / Status, says in one sentence whether all is well and has one button when something is to be done.
Below it stand the system, its protection, the disk, the last backup and Memo; a tap leads to the page or the program for
it. What the backup program wrote down is read from `~/.local/state/hale/backup.json`.

The page Temalar / Themes shows the designs that the person saved and the desktops of Hale, each drawn as what it is, and
further down other colours, the last changes and the default. A tap tries a design: the desktop changes at once, and a bar
on every page keeps it or goes back, also when the window is opened later. A design without a name is saved by
`hale-design` before anything is tried. Own designs can be saved, renamed and deleted. All of that is done by `hale-design`
of [design](https://github.com/HaleLinux/design), run as the person; with an older one that knows no desktops a tap takes
a ready look, as it was. The way back to the default asks twice: first the page says what will be gone, then a button at another place has
to be held. Afterwards it can be taken back at once. No key leads there.

## Building

Rust 1.90 or newer. The window is drawn with [ui](https://github.com/HaleLinux/ui).

    make            # build/hale-center
    make check      # format, lints, tests
    make install DESTDIR=… PREFIX=/usr

Tests need `dbus-daemon`. With `HALE_CENTER_OUT=folder make test` they keep a picture of every page
there: both languages, night and day, ordinary, long and empty content, small and large windows, and all of that on
every desktop in the folder `desks`. `tests/world/*.json` are real answers of `hale-design`, `tests/looks` copies of `looks` in
`design`.

`make real CORE=../core` asks the real `haled` and `hale-session` of a built core, on a bus of their own,
and goes the whole way of an update with them. Only `bootc`, `systemd-run`, the step that takes the
accounts along to an older version and the approval screen are played, by the programs in `tests/real`.
It needs `proot`, and root.

`make desktop TREE=…` runs the program in the KWin of an unpacked image, types into it, and measures
what it costs. The services are played by `examples/fake-hale.rs`, which also helps to look at the window
on a computer without Hale:

    cargo run --example fake-hale & DBUS_SYSTEM_BUS_ADDRESS=$DBUS_SESSION_BUS_ADDRESS cargo run

## Where things are

| | |
|---|---|
| `src/app` | the window: what is known, what is going on, what every key means |
| `src/pages` | the six pages; `look/` the designs, the bar of a trial and the small questions, `status/` the checks |
| `src/bus`, `src/work.rs` | questions and requests to the services, never in the window's thread |
| `src/design.rs`, `src/follow.rs` | runs `hale-design`, and hears when the look was changed elsewhere |
| `src/model`, `src/facts.rs` | what the services and the computer say |
| `src/report` | the report, and what is taken out of it |

## Licence

GPL-3.0-or-later, see `LICENSE`.
