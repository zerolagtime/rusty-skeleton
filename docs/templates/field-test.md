# Field test: *what was tested*

- **Date:**
- **Build:** *commit hash*
- **Who and where:** *the person, the device, the room (light, distance, glasses...)*

## Before the test

- **What this test settles:** *assumption # in RISKS.md, or the plan's phase test*
- **What would count as success, decided beforehand:**
- **The request sent to the person** (keep it this short):
  1. *The one command to run.*
  2. *What to do, in three steps or fewer, and for how long (aim for under five minutes).*
  3. *What to send back: the recording file, and a sentence on how it went.*

## After the test

### What the person said

*Their words, before any data is looked at. If they said nothing, ask one open question:
"what got in the way?" Do not guess.*

### What the numbers show

*From the recording, by `tools/replay` or a script. Counts and rates, with the command
that produced them.*

### Where the two disagree

*For example: the log shows 30 short blinks; the person did not mention blinking. That is a
question to ask, not a conclusion.*

## Conclusions

- *Assumption # now holds / is false / is still open.*
- *What changes.*

## Cost to the person

*How long it took them and how tiring it was. If the last two tests failed on the same
assumption, stop building and discuss alternatives.*
