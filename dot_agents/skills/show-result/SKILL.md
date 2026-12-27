---
name: show-result
description: >
  Put a result in front of the user: open the page, file, image, video, pull
  request or folder in their own app, after checking that it renders and is
  the newest version. Use when the user says "open it up", "open it up so I
  can see", "show me", "let me see it", "open again", "pull it up", "preview
  it", "open them all", "show me the before and after", or "open the folder",
  even when they do not say what "it" is. Do NOT use to judge or fix how a
  screen looks (use style-brand), to record a demo for a README (use
  write-readme), or to report open work (use work-status).
allowed-tools: Read, Grep, Glob, Bash
user-invocable: true
metadata:
  title: Show Result
  category: workflow
---

# Show Result

"Open it" means: the thing appears on the user's screen, in their own app,
and it is the version you just talked about. A path or a link in the reply is
not enough.

## Steps

1. **Name the target.** "It" is the last thing made or changed in this
   session. If two things fit, open both. Ask only when nothing fits.

2. **Make it current.** Rebuild or restart when the source is newer than the
   output. "Open again" after an edit always means the new version.

3. **Look at it first.** Take a screenshot or read the file yourself. A blank
   page, a missing image or an error is a bug to fix before you open it.

4. **Open it in the user's own app**, all targets in one command:

   | Target | macOS | Linux |
   |---|---|---|
   | File, image, video, PDF, HTML file | `open <file> <file>` | `xdg-open <file>` |
   | Web page or dev server | `open <url>` | `xdg-open <url>` |
   | Pull request | `gh pr view <n> --web` | same |
   | Folder, only when they ask for it | `open <folder>` | `xdg-open <folder>` |
   | Code change | `gh pr diff <n>` in the reply, or the pull request page | same |

5. **Say what is open in one line**, with the full path or URL. Then name what
   to look at, if one part changed.

## Rules

- Open the file, not its folder. A Finder window makes the user search again.
- Use their browser, not an automated one. A test browser has no sign-in and
  closes when the session ends.
- For before and after, open both at the same size, or make one image with the
  two side by side. Label them.
- With more than five images, make one contact sheet and open that.
- Leave the dev server running while they look. Say its port, and stop it when
  they are done. It stops with the session: start it with `KEEP_DEV_SERVER=1`
  when they want it longer.
- Text they asked to see goes in the reply, not in an editor.

## Gotchas

- `open` returns success before the app has loaded. Success is not proof that
  the page rendered: step 3 is.
- An HTML file opened as `file://` cannot load modules or fetch data. Serve
  the folder and open `http://127.0.0.1:<port>` instead.
- A browser can show a cached page. Add a query such as `?v=2` when the
  content changed and the URL did not.
- Over SSH, `open` acts on the remote machine. Give the URL instead.
