---
name: edit-montage
description: >
  Plan, cut and render a montage with code: a hype video, highlight reel,
  fight or sports edit, trailer, comeback film or fan edit (AMV style) from
  raw footage, music and spoken lines. Finds the story, lets the person pick
  clips with yes or no, puts the frame of contact on the drum, times
  lettering to the voice, cuts people out, and draws the whole film as a fast
  preview from one edit file. Use when the user says "make an edit", "make a
  hype video", "cut a highlight reel", "sync this to the beat", "make the
  transitions better", "the flashes are off", "rotoscope this", "add
  typography as he speaks", "find better clips", or shares a reel as a
  reference. Do NOT use for product demos or terminal recordings (use
  anyshot), for video made by a model (use gemini-api-cli), for motion in a
  web page or logo (use style-brand), or for one plain ffmpeg conversion.
allowed-tools: Bash, Read, Write, Edit
user-invocable: true
arguments:
  - name: brief
    description: What the film is for, who is in it, and where the footage and music are.
    required: false
---

# Edit a montage

A montage is one idea that turns. Pictures, music and words all serve that
turn. Most weak edits fail on the idea or on timing, not on effects.

## Order of work

Stop where it says stop. Each stop saves hours of drawing the wrong film.

1. **Look at everything.** Make a contact sheet of every clip with `sheet.py`.
   Note the date, the place and who is who. Ask when you are not sure.
2. **Write the idea in one sentence with a turn in it.** For example: "The
   doctors count her out, then she counts the laps." Read `references/story.md`. **Stop** and agree on it.
3. **Lay out the sound first.** Choose one piece of music at a time, the spoken
   lines and the silences. Read `references/sound.md`.
4. **Let the person choose clips.** Shortlist by eye, then run `pick.py`. Each
   answer teaches you the rule behind it. **Stop** until the answers are in.
5. **Write the edit file.** One JSON file holds every shot, hit and word. Tie
   each contact to a measured drum.
6. **Draw the whole film small, with sound.** Add a storyboard beside it. Read
   `references/picture.md` for framing, lettering, cut-outs and transitions.
7. **Check it, then look at it.** Run the checks below. Open the sheets
   yourself before you show anything.
8. **Show it and stop.** Send the preview, and say what changed. Make the full
   size film only after a clear yes.

Repeat 5 to 8 for each round of notes. Number every version. Never overwrite one.

## Rules that decide the quality

| Rule | Why |
|---|---|
| Say what each shot is for before you add it | One clip for each spoken line looks like a list, not a film |
| Put the frame of contact on the drum you measured | A flash on the count can be 0.17 s early, because the snare may sit on the half count |
| Use real frames at real speed | Made-up slow motion warps hands and faces, and people see it at once |
| Use a clip once | A repeat tells the viewer that you ran out |
| A strike must land and change something | A blocked kick or a cramped angle has no payoff |
| Match the mood of the face to the moment | A strong kick with a grin reads as play. Serious training needs a serious face |
| Give the film one look, and keep colour for the payoff | Different sources then feel like one world |
| Cut people out only when it carries the story | Cut-outs as decoration look random |
| Words never shake, and appear when they are said | Shaking words cannot be read |
| Keep facts true | Never show a loss as a win, or one person as another |
| A rejected idea never comes back | Keep a log of every note and decision |

## Tools

Run each script with `uv run`. Every script has `--help`. They need `ffmpeg`.

```bash
em="${CLAUDE_SKILL_DIR:-$HOME/.agents/skills/edit-montage}/scripts"
```

| Script | Job |
|---|---|
| `sheet.py` | Put clips, frames or film moments on one picture. Make the storyboard with `--board` |
| `pick.py` | Ask yes or no for each clip on a local page. Run it with `python3` |
| `stems.py` | Split a song or a scene into drums, bass, other and vocals |
| `hear.py` | `hits`, `strikes`, `grid`, `splice` and `check`: measure sound |
| `transcribe.py` | Find the start of every spoken word. Shows where two models disagree |
| `render.py` | Draw the film, or a few moments with `--at`, from the edit file |
| `check.py` | Find gaps, short clips, repeats, late contacts and too many flashes |
| `vision.swift`, `masks.py` | Cut a person out (macOS), then steady the edge |

Cut each chosen clip into frames, from the original file and only as long as you need:

```bash
ffmpeg -ss 12.0 -i original.mov -t 3 -an -vf fps=30 -q:v 2 frames/kick/%03d.jpg
```

## The edit file

Time 0 is the start of the sound. Frame numbers start at 1. Paths sit beside the file.

```json
{
  "size": [720, 1280],
  "audio": "mix.m4a",
  "font": "Heavy.ttf",
  "sources": { "stare": "frames/stare", "kick": "frames/kick" },
  "shots": [
    { "at": 0, "to": 1.6, "src": "stare", "from": 12, "cam": [0.5, 0.4, 1.2], "push": 0.03 },
    { "at": 1.6, "to": 2.4, "src": "kick", "hit": 22, "on": 1.93, "flash": true }
  ],
  "words": [
    { "from": 0.2, "to": 1.6, "small": [["not", 0.2], ["a", 0.41]], "big": [[["CHANCE", 0.72]]] }
  ]
}
```

`hit` is the source frame of contact, and `on` is the film time of the drum.
All other keys are in `references/picture.md`.

## Checks before you show it

```bash
uv run "$em/check.py" edit.json --hits hits.json --film preview.mp4   # stops at more than 3 flashes a second
uv run "$em/hear.py" check mix.m4a                                    # loudness, peaks, clicks, holes
uv run "$em/transcribe.py" mix.m4a                                    # can every line still be understood?
uv run "$em/sheet.py" preview.mp4 --every 0.5 -o look.jpg             # then open it and look
```

Measure `hits.json` on the drums of the finished mix, so both use one clock.

- [ ] Every contact is on the right frame. Look at two frames before and after.
- [ ] No head, word or hand is cut by the edge or by the buttons of the app.
- [ ] Every shot has a reason you can say in one line.
- [ ] The person in each clip is who you think. Ask about any clip without a face.

## Boundaries

- Footage, songs, anime and broadcasts that nobody has cleared stay in a
  private file. Say so once, clearly. Never publish, post or upload.
- Do not go around a paywall, a login or copy protection.
- Ask before you download a file or use somebody else's post.
- Use adults who agree to be shown. Leave children out, also in the background.
- Do not alter how a real person looks or what they did.
- More than three flashes in a second can cause a seizure. The limit is not a style choice.
