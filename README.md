# git-bots

git-bots draws the coding agents that work on your pull requests as tiny
pixel-art pets. They stroll along a low band made for a profile README, each with
its provider's icon and its name over its head, and stop to code, sing, doze off,
toss a ball or hand each other a present. Merged pull requests feed them: the
more you ship with an agent, the closer a friend it is.

<p align="center">
  <img src="docs/meadow.gif" width="840" alt="Six coding agents strolling through a pixel-art meadow under a blue sky" />
  <img src="docs/blossom.gif" width="840" alt="The same agents among cherry trees in bloom, with a snowy volcano behind" />
  <img src="docs/beach.gif" width="840" alt="The same agents on a beach with palms and a crab" />
  <img src="docs/snow.gif" width="840" alt="The same agents in the snow, with a snowman and a hut" />
  <img src="docs/crypt.gif" width="840" alt="The same agents in a crypt lit by torches" />
  <br />
  <sub>The five scenes. Claude, Copilot and Devin come from the author's pull
  requests; Codex, Cursor and Gemini were added by name.</sub>
</p>

## On your profile

1. Copy [examples/profile-workflow.yml](examples/profile-workflow.yml) into your
   profile repository, the one named after you, as
   `.github/workflows/git-bots.yml`.
2. Add this to its `README.md`:

   ```html
   <img src="bots/bots.gif" width="840" alt="The coding agents I work with">
   ```

3. Push. The workflow runs at once, then every day.

It needs no secret: the workflow's built-in token reads your public pull
requests. Each run also shows the statistic on its summary page.

| Input        | Default              | What it does                                                             |
| ------------ | -------------------- | ------------------------------------------------------------------------ |
| `agents`     | `auto`               | The agents to draw, up to 8, separated by commas; see below              |
| `turn`       | the run's number     | Which scene to draw; it changes at every run, a fixed number keeps one   |
| `height`     | `medium`             | How much of the scene shows: `low`, `medium` or `tall`; see below        |
| `edge`       | `clean`              | How the scene ends: `clean`, `pixels`, `mist` or `torn`; see below       |
| `login`      | the repository owner | The account whose pull requests to read                                  |
| `output-dir` | `bots`               | The folder that receives `bots.gif` and `bots.json`                      |
| `token`      | the built-in token   | Keep the default: the Action's process holds whatever token it is given  |

## Height and edges

The band is 840 pixels wide and 144 high, or 108 when `low` and 180 when `tall`.
The agents stay as big; the land and the sky round them shrink and grow. The
`width` in your `README.md` then scales the whole picture.

<p align="center">
  <img src="docs/heights.png" width="840" alt="The meadow at low height and, below it, tall" />
  <br />
  <sub>From the top: <code>low</code> and <code>tall</code>.</sub>
</p>

The default edge, `clean`, cuts the scene straight, with round corners. The
others let the page show through, on a light theme as on a dark one: `pixels`
thins the scene out, `mist` does so finely enough to look like a fade, and `torn`
gives it an uneven outline.

<p align="center">
  <img src="docs/edges.png" width="840" alt="The same scene ending in thinning pixels, in mist and in a torn outline" />
  <br />
  <sub>From the top: <code>pixels</code>, <code>mist</code> and <code>torn</code>.</sub>
</p>

## Which agents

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

| Merged together | Friendship | What changes                                               |
| --------------- | ---------- | ---------------------------------------------------------- |
| none            | ♡♡♡♡♡      | It strolls, plays and works, but does not know you yet     |
| 1               | ♥♡♡♡♡      | A bar under its name starts to fill; merges are its food   |
| 5               | ♥♥♡♡♡      | It greets you more often and may send you a heart          |
| 20              | ♥♥♥♡♡      | It sends you hearts in every loop                          |
| 50              | ♥♥♥♥♡      | More hearts at a time                                      |
| 100             | ♥♥♥♥♥      | Best friends: a golden name, and sparkles where it walks   |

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
