# Sound

Lay out the sound before the pictures. The cut follows it.

## Order

1. Write a timeline: music, spoken lines, silence, and one biggest hit.
2. Play one piece of music at a time. Let a song end on its own last hit.
3. Leave air. Silence before a big hit makes it bigger. About 0.4 s is enough.
4. Let the next scene's sound start early, under black.

A person's own world has music in it: a ritual, a crowd, a corner, a gym. Try
it before you look for another song. Clean it with `stems.py`, and keep it.

## Find the drums

```bash
uv run "$em/stems.py" song.m4a -o stems/song --from 40 --to 70
uv run "$em/hear.py" hits stems/song/drums.wav -o hits.json
uv run "$em/hear.py" grid hits.json
```

- `grid` shows where kicks and snares sit. In half-time songs the snare often
  sits between two counts.
- Put the wind-up on the kick. Put the contact and the flash on the snare.
- A contact within one film frame of the drum looks exact.

## Find the contact in a clip

A clip with its own sound names the frame:

```bash
uv run "$em/hear.py" strikes clip.mp4 --fps 30
```

Check two frames on each side by eye. The contact is the first frame where the
two things touch. If the clip has music over it, use your eyes only.

## Join two parts of a song

Match the rhythm of one bar before the jump with one bar after it:

```bash
uv run "$em/hear.py" splice song.m4a --leave 45 --land 182 --bar 1.9
```

Trust a fit over 0.8. Land where the melody also starts a phrase.

## Voices

- Take the voice from `stems.py`. When a voice breaks up after separation, use
  the scene's own sound instead, and keep the song out from under it.
- Under a voice, lower the song by about 8 dB, and cut 700 to 4200 Hz a little more.
- Find word times with `transcribe.py`. A speech tool can be 0.1 to 1 s off, so
  the script moves each word to the moment when the voice rises.
- When two models hear different words, ask a person. Never letter a guess.

## Sounds you can make

Short code makes a heartbeat, a rush of air that stops, and a low drop. Use
them at three or four places, not at each cut. Put a real recording of the room
or the crowd under silence, so that the film does not feel switched off.

## Before you show it

- About -14 LUFS, and the highest peak under -1 dBFS.
- No clicks and no holes: `hear.py check`.
- Quiet parts stay within about 8 dB of the rest, or a phone will lose them.
- Run `transcribe.py` on the finished mix. A line the tool cannot read is
  usually a line that people cannot hear.
