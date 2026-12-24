# Designing Voicy for ADHD

This is the research behind Voicy's **Focus mode** (the ADHD mode) and the
design rules it sets for the whole app. Each rule says how strong its evidence
is, because a lot of "ADHD design" advice online is opinion presented as fact.

**Evidence levels**

- **Research:** peer-reviewed studies or W3C guidance.
- **Consistent practice:** recommended across clinical sources (such as CHADD)
  and award-winning ADHD apps, but not tested as an interface design.
- **Weak:** vendor claims or anecdote.
- **Contradicted:** studies point the other way.

## What ADHD changes about using software

### 1. Waiting is worse than it looks

**Evidence: research.**

Delay aversion is the motivation to escape or avoid waiting. Sonuga-Barke's
model treats it as one of the core processes behind ADHD symptoms. Studies find
that the _experience of waiting itself_ drives the preference for immediate
outcomes, not just the size of the reward. The UK and Hong Kong samples showed
the same effect.

**For Voicy:** speed _is_ the accessibility feature. Every dictation must:

- respond instantly: the overlay appears the moment the key goes down
- show that something is happening during any wait: live mic level while
  recording, then a visible "writing" state
- finish fast: formatting in about 0.1–0.2 s, which is why Voicy trains its
  own small formatting model instead of using a larger one

A silent pause after you let go of the key is the worst case: it feels broken.

### 2. Working memory is small, so keep things in sight

**Evidence: consistent practice**, based on Barkley's executive-function
research.

Working memory holds small amounts of information for seconds, and it breaks
easily when you're distracted. Barkley's "point of performance" approach puts
the support into the environment at the moment it's needed, rather than
relying on memory. Event cues ("when X happens") work better than monitoring
the clock.

**For Voicy:**

- **Always visible:** the shortcut is drawn as keycaps on every screen, so you
  never have to remember it.
- **Last result kept:** your last dictation stays on Home with a one-click
  Copy, and Paste-last (Alt+Shift+Z) recovers it if it went to the wrong
  window.
- **No hidden state:** if Voicy is in hands-free mode, Command Mode or Focus
  mode, it says so where you're looking: the overlay pill and the sidebar.

### 3. Choices are expensive

**Evidence: research on ADHD and decision-making; choice overload in general.**

In a 2025 study of 50 adults with ADHD, 82% reported frequent difficulty
making decisions, and it tracked their executive-dysfunction scores. When a
choice costs more effort than a person has available, it stops feeling like an
option and becomes a block.

**For Voicy:**

- **Good defaults:** Voicy works with zero setup, and it chooses the model and
  languages for you.
- **Short settings in Focus mode:** only the settings people actually change
  are shown, and the rest go under one "More settings" link.
- **One main action per screen.** At most one accent-colored button is
  visible at a time.

### 4. Movement grabs attention, and it's hard to look away

**Evidence: research (mixed).**

Studies of adults with ADHD traits found more sensitivity to cues in the far
edge of vision. The more recent work suggests the difficulty is mainly in
_letting go_ after attention is grabbed, more than in resisting the grab
itself. Either way, motion you didn't ask for costs focus.

**For Voicy:**

- **Motion only as feedback:** something moves only because you did something.
  Nothing loops, shimmers, pulses or plays by itself.
- **Focus mode:** transitions become short fades with no sliding or scaling.
  The system "reduce motion" setting is honored in both modes.
- **No unread markers:** no badges, red dots or counters. Learned words are
  collected quietly on the Learning page instead of popping up.

### 5. Streaks and guilt backfire

**Evidence: weak to mixed.**

Some studies report gamification raising engagement. Others argue that broken
streaks bring shame, and research on rejection sensitivity suggests that's
plausible. No controlled ADHD trial settles it. The safe design is to keep
immediate positive feedback and drop anything that can be "lost".

**For Voicy:**

- **Cumulative progress only:** "time saved this week", "words dictated".
- **Nothing to break:** no streaks, levels or "you missed a day".
- **No guilt in copy:** text never mentions what you _didn't_ do.

### 6. Walls of text are hard to read

**Evidence: consistent practice.** W3C COGA guidance is in the same direction
("Avoid too much content", "Make the purpose of your page clear").

Chunking long text and previewing its structure are the most consistently
recommended reading strategies for ADHD. Weak working memory makes it hard to
hold the main idea through a long paragraph.

**For Voicy (dictated text):** Focus mode turns on **Scannable** formatting:

- **Short paragraphs:** one idea per paragraph, at most two sentences.
- **Bullets for lists:** in-sentence lists of three or more things become
  bullets.
- **Never new words:** it only re-lays-out what you said. Voicy's guard still
  rejects any output that adds words or flips meaning.

**For Voicy (interface copy):**

- **Short labels:** one idea per line.
- **Explanations on demand:** a single short line of help, never a paragraph.
- **Readable lines:** at most about 60 characters per line.

### 7. Things that _don't_ work, so Voicy doesn't do them

**Bionic Reading (bold word beginnings). Evidence: contradicted.**

Eye-tracking studies (Snell 2024; Možina et al. 2025) found no gain in reading
speed or comprehension, and one found slower reading. No rigorous ADHD trial
exists.

**Gamified streaks.** See principle 5.

**"Dopamine" decorations:** confetti, celebration animations and sound
effects. They are distraction by definition (principle 4).

### 8. Time slips by unnoticed

**Evidence: consistent practice.**

Time blindness is reported almost universally in interviews with ADHD adults.
Showing elapsed time while a task runs helps people "feel" time.

**For Voicy:** the overlay shows elapsed time while recording, which matters
most for long hands-free dictations. Focus mode never covers the system clock.

### 9. Let people tune it, but don't make them

**Evidence: consistent practice.**

- Tiimo won Apple's 2024 Design Award for Inclusivity, largely for
  personalization: themes, fonts and visual organization.
- A Swedish interview study proposes eight ADHD accessibility guidelines,
  including detailed control over notifications.

**For Voicy:**

- **A two-way switch:** Focus mode is one switch, Normal ↔ Focus, in the
  sidebar.
- **Separate parts:** each part (Scannable formatting, calm motion, short
  settings) can still be turned on or off on its own under Settings → Focus
  mode.
- **Off by default.** Turning it on is one click, and nothing about it is
  locked.

## Focus mode at a glance

|               | Normal                                      | Focus                                                                 |
| ------------- | ------------------------------------------- | --------------------------------------------------------------------- |
| Home          | Stats, recent dictations, tips              | One card: the shortcut, your last dictation with Copy, and time saved |
| Settings      | All sections                                | The settings people change, plus "More settings"                      |
| Motion        | Short slides and fades (Apple-style easing) | Fades only, 120 ms                                                    |
| Type          | 15 px body                                  | 16 px body, more spacing, narrower lines                              |
| Accent color  | Orange for the main action and recording    | Orange only for the one main action and for recording                 |
| Learned words | A small toast                               | Collected silently on the Learning page                               |
| Dictated text | Paragraphs, lists when you enumerate        | Scannable: short paragraphs, bullets for 3+ things                    |
| Overlay       | Pill with mic level                         | Pill with mic level and elapsed time                                  |

## Sources

- Sonuga-Barke and colleagues on delay aversion in ADHD:
  [Southampton](https://eprints.soton.ac.uk/397632),
  [PubMed 17076754](https://pubmed.ncbi.nlm.nih.gov/17076754/),
  [Chronaki et al. 2019](https://clok.uclan.ac.uk/id/eprint/29134/1/Chronaki%20et%20al%202019.pdf),
  [UK and Hong Kong study](https://hub.hku.hk/bitstream/10722/344111/1/content.pdf)
- [ADHD and Decision Paralysis (2025)](https://pmc.ncbi.nlm.nih.gov/articles/PMC12438291/)
- Attention capture and disengagement in adults with ADHD:
  [PMC12330872](https://pmc.ncbi.nlm.nih.gov/articles/PMC12330872),
  [Panagiotidi et al.](https://eprints.whiterose.ac.uk/107199/)
- Working memory and external cues:
  [CHADD, prospective memory](https://chadd.org/attention-article/remembering-the-future-how-adhd-affects-prospective-memory-and-how-to-work-with-it/),
  [Barkley, chapter 9 excerpt](https://www.guilford.com/excerpts/barkley18_ch9.pdf?t=1)
- [W3C COGA: Making Content Usable for People with Cognitive and Learning Disabilities](https://www.w3.org/TR/coga-usable/)
- [Inclusive Recommender Systems: Addressing Needs of Users with ADHD (ACM)](https://dl.acm.org/doi/10.1145/3769427)
- ["What do ADHDers need?" (interview study and guidelines)](https://www.diva-portal.org/smash/get/diva2:1767427/FULLTEXT02)
- Bionic Reading:
  [eye-tracking study (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC12565662/),
  [Možina et al. 2025](https://journals.sagepub.com/doi/10.1177/21582440251376158)
- [Reading comprehension in ADHD (RSVP study, 2025)](https://pubmed.ncbi.nlm.nih.gov/41277242/)
- [CHADD, reading comprehension and executive function](https://chadd.org/adhd-news/adhd-news-educators/reading-comprehension-and-executive-function/)
- [Tiimo, Apple Design Award for Inclusivity](https://apps.apple.com/ca/app/id1480220328?l=en-ca)
- [Wispr Flow, Smart Formatting](https://docs.wisprflow.ai/articles/5373093536-how-do-i-use-smart-formatting-backtrack)
