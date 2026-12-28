<h1 align="center">
  <img src="docs/hero.gif" width="840" alt="git-bots" />
</h1>

<p align="center">
  <a href="https://github.com/exdsgift/git-bots/releases"><img src="https://img.shields.io/github/v/release/exdsgift/git-bots?style=flat-square&color=8957e5" alt="Latest release" /></a>
  <a href="https://github.com/exdsgift/git-bots/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/exdsgift/git-bots/ci.yml?branch=main&style=flat-square" alt="CI status" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/exdsgift/git-bots?style=flat-square&color=6f92e8" alt="MIT license" /></a>
</p>

<p align="center">
  <a href="#set-it-up">Set it up</a> ·
  <a href="#let-your-coding-agent-do-it">Let your agent do it</a> ·
  <a href="#make-it-yours">Make it yours</a> ·
  <a href="#which-agents">Agents</a> ·
  <a href="#friendship">Friendship</a>
</p>

git-bots draws the coding agents that work on your pull requests as tiny
pixel-art pets. They stroll along a low band made for a profile README, each with
its provider's icon and its name over its head, and stop to code, sing, doze off,
toss a ball or hand each other a present. Merged pull requests feed them: the
more you ship with an agent, the closer a friend it is.

## Set it up

It takes a few minutes and no secret: the workflow's built-in token reads your
public pull requests.

1. **Open your profile repository**, the public one named after you, such as
   `octocat/octocat`. If you have none, [create it](https://github.com/new) with
   a README.
2. **Add the workflow.** Copy
   [examples/profile-workflow.yml](examples/profile-workflow.yml) into it as
   `.github/workflows/git-bots.yml`.
3. **Add the picture** to its `README.md`, where you want it:

   ```html
   <p align="center">
     <img src="bots/bots.gif" width="520" alt="The coding agents I work with">
   </p>
   ```

4. **Push.** The workflow runs at once, then every day. The picture shows up when
   the first run ends, after about a minute.

Each run also shows the statistic on its summary page.

### Let your coding agent do it

<p align="center">
  <img src="docs/setup.gif" width="420" alt="Claude asks Codex a question while Cursor types on a tiny laptop" />
</p>

Paste this into Claude Code, Codex, Cursor or any agent that can use `git` and
the [GitHub CLI](https://cli.github.com):

```text
Set up git-bots on my GitHub profile: https://github.com/exdsgift/git-bots

1. Read its README, then ask me the questions under "What it will ask you", all
   at once and with the defaults marked.
2. Clone my profile repository, the public one named after my username. If it
   does not exist, ask me before you create it.
3. Copy examples/profile-workflow.yml into it as .github/workflows/git-bots.yml,
   with my answers in it, and add the picture to README.md where I said. Change
   nothing else.
4. Show me the diff, and push only after I say yes.
5. Wait for the git-bots workflow to end, check that bots/bots.gif is there, and
   give me the link to my profile. If the run failed, or warns that it found no
   agent, tell me why and what you suggest.
```

#### What it will ask you

| Question                                 | Default                           | You could say            | What it sets               |
| ---------------------------------------- | --------------------------------- | ------------------------ | -------------------------- |
| Which agents should be in the band?      | those found in your pull requests | "Add Codex to them"      | `agents: auto, codex`      |
| How much of the scene should show?       | medium                            | "Little, I have no room" | `height: low`              |
| How should the scene end?                | a clean cut                       | "Fade into the page"     | `edge: mist`               |
| A new scene at every run, or always one? | a new one                         | "Always the beach"       | `turn: 2`                  |
| How often should it be drawn again?      | every day                         | "Every Monday"           | `cron: "50 0 * * 1"`       |
| Where in your README, and how wide?      | on top, centred, 520 pixels       | "Under my bio, 400 wide" | the picture in `README.md` |

Answer "the defaults" to skip them all. `agents`, `height`, `edge` and `turn` go
under `with:` in the workflow, `cron` under `schedule:`.

### If the picture does not show

- **The first run has not ended, or it failed.** The Actions tab of your profile
  repository says which.
- **It found no agent.** None of your public pull requests carries a signature.
  Name some agents yourself, as in `agents: claude, codex`.
- **Your agent cannot push the workflow.** The GitHub CLI needs leave to change
  workflows: `gh auth refresh -h github.com -s workflow`.

## Make it yours

These go under `with:` in the workflow.

| Input        | Default              | What it does                                                             |
| ------------ | -------------------- | ------------------------------------------------------------------------ |
| `agents`     | `auto`               | The agents to draw, up to 8, separated by commas; see below              |
| `turn`       | the run's number     | Which scene to draw; it changes at every run, a fixed number keeps one   |
| `height`     | `medium`             | How much of the scene shows: `low`, `medium` or `tall`; see below        |
| `edge`       | `clean`              | How the scene ends: `clean`, `pixels`, `mist` or `torn`; see below       |
| `login`      | the repository owner | The account whose pull requests to read                                  |
| `output-dir` | `bots`               | The folder that receives `bots.gif` and `bots.json`                      |
| `token`      | the built-in token   | Keep the default: the Action's process holds whatever token it is given  |

### Scenes

Each run draws the next scene. A fixed `turn` keeps one.

<table>
  <tr>
    <td align="center"><img src="docs/scene-meadow.png" width="400" alt="The agents in a meadow under a blue sky" /><br />Meadow, <code>turn: 0</code></td>
    <td align="center"><img src="docs/scene-blossom.png" width="400" alt="The agents among cherry trees in bloom, with a snowy volcano behind" /><br />Blossom, <code>turn: 1</code></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/scene-beach.png" width="400" alt="The agents on a beach with palms" /><br />Beach, <code>turn: 2</code></td>
    <td align="center"><img src="docs/scene-snow.png" width="400" alt="The agents in the snow, with firs and a hut" /><br />Snow, <code>turn: 3</code></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/scene-crypt.png" width="400" alt="The agents in a crypt lit by torches" /><br />Crypt, <code>turn: 4</code></td>
    <td align="center">Then the meadow again.</td>
  </tr>
</table>

### Height

The band is 840 pixels wide and 144 high, or 108 when `low` and 180 when `tall`.
The agents stay as big; the land and the sky round them shrink and grow. The
`width` in your `README.md` then scales the whole picture.

<table>
  <tr>
    <td><code>low</code></td>
    <td><img src="docs/height-low.png" width="640" alt="The meadow, 108 pixels high" /></td>
  </tr>
  <tr>
    <td><code>medium</code></td>
    <td><img src="docs/height-medium.png" width="640" alt="The meadow, 144 pixels high" /></td>
  </tr>
  <tr>
    <td><code>tall</code></td>
    <td><img src="docs/height-tall.png" width="640" alt="The meadow, 180 pixels high" /></td>
  </tr>
</table>

### Edge

The default edge, `clean`, cuts the scene straight, with round corners. The
others let the page show through, on a light theme as on a dark one.

<table>
  <tr>
    <td align="center"><img src="docs/edge-clean.png" width="400" alt="A scene with round corners" /><br /><code>clean</code></td>
    <td align="center"><img src="docs/edge-pixels.png" width="400" alt="A scene that thins out in coarse pixels" /><br /><code>pixels</code></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/edge-mist.png" width="400" alt="A scene that fades like mist" /><br /><code>mist</code></td>
    <td align="center"><img src="docs/edge-torn.png" width="400" alt="A scene with an uneven outline" /><br /><code>torn</code></td>
  </tr>
</table>

## Which agents

<p align="center">
  <img src="docs/agents.gif" width="840" alt="All 27 agents, each with its icon and name, waving, dancing and singing" />
</p>

`auto` draws the agents found in your public pull requests since 2023, own
repositories included. An agent counts where it signed: a co-author trailer, the
link it adds to a description, the name it gives a branch, or a review by its
bot. A pull request that only mentions an agent does not count.

Name agents to choose them yourself: `claude, codex, cursor` draws just those
three, and `auto, codex` adds Codex to the ones found. All 27:

> aider, amp, antigravity, claude, cline, codex, copilot, cursor, devin, droid,
> gemini, goose, grok, jules, junie, kilocode, kimi, kiro, mistral, opencode,
> openhands, pi, qwen, replit, roocode, trae, windsurf

Cline leaves no signature, and Kilo Code and Windsurf only sign reviews, so name
them if you use them. An agent also goes unseen if you turned its signature off.

## Friendship

<table>
  <tr>
    <th></th>
    <th>Merged together</th>
    <th>Friendship</th>
    <th>What changes</th>
  </tr>
  <tr>
    <td><img src="docs/friend-0.gif" width="138" alt="" /></td>
    <td align="center">none</td>
    <td>♡♡♡♡♡</td>
    <td>It strolls, plays and works, but does not know you yet</td>
  </tr>
  <tr>
    <td><img src="docs/friend-1.gif" width="138" alt="" /></td>
    <td align="center">1</td>
    <td>♥♡♡♡♡</td>
    <td>A bar under its name starts to fill; merges are its food</td>
  </tr>
  <tr>
    <td><img src="docs/friend-2.gif" width="138" alt="" /></td>
    <td align="center">5</td>
    <td>♥♥♡♡♡</td>
    <td>It greets you more often and may send you a heart</td>
  </tr>
  <tr>
    <td><img src="docs/friend-3.gif" width="138" alt="" /></td>
    <td align="center">20</td>
    <td>♥♥♥♡♡</td>
    <td>It sends you hearts in every loop</td>
  </tr>
  <tr>
    <td><img src="docs/friend-4.gif" width="138" alt="" /></td>
    <td align="center">50</td>
    <td>♥♥♥♥♡</td>
    <td>More hearts at a time</td>
  </tr>
  <tr>
    <td><img src="docs/friend-5.gif" width="138" alt="" /></td>
    <td align="center">100</td>
    <td>♥♥♥♥♥</td>
    <td>Best friends: a golden name, and sparkles where it walks</td>
  </tr>
</table>

An agent that had a pull request merged in the last 14 days catches one and
munches it. After longer than that it misses you: it dreams of a pull request,
plays less and sleeps more. Friendship itself never goes down.

## On the command line

Take a binary from the [releases page](https://github.com/exdsgift/git-bots/releases),
or build one with Rust at or above the `rust-version` in [Cargo.toml](Cargo.toml).
Reading pull requests takes the [GitHub CLI](https://cli.github.com),
authenticated.

```sh
git-bots LOGIN --output-dir out
# Draw again from out/bots.json, without the network:
git-bots --output-dir out --agents "auto, codex" --turn 1 --height tall --edge mist
```

The same agents, as close and as fed, in the same scene, height and edge give
the same file byte for byte, so a profile repository stores each drawing once,
not one a day.

## Credits

The icons are drawn from [Lobe Icons](https://github.com/lobehub/lobe-icons),
MIT, and from the GitHub profiles of Aider and Factory. Names and icons belong to
their owners, who have no part in this project.

## Author

**Gabriele Durante**

- GitHub: [@exdsgift](https://github.com/exdsgift)

## License

MIT. See [LICENSE](LICENSE).
