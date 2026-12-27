Billhound

Billhound is an Android app that warns people about fraudulent text messages, in Spanish and English. It shows the warning signs in simple words, and the person always decides.

What it will do

The app checks each text message when it arrives, on the phone and without sending it anywhere. If it finds warning signs, it shows a notification. One tap explains the signs and suggests what to do next.

The user keeps their usual messaging app. They can also check a message by hand, see what to do after opening a link or sharing data, and learn how to contact their bank safely.

On phones with enough capacity, the user can add an optional assistant that answers questions about the warning.

Status

There is no code yet. The idea is in docs/proposal/Proposal.md and the technology in docs/proposal/Design.md. Nothing has been tested on a phone.

The first step is a small test app. It must show that Android lets Billhound receive text messages while it is closed. Google must also accept this use, because the main function depends on it. docs/experiments.md explains how to test it.

Start working

After cloning, run this once. It turns on the hooks that check the names of branches and commits.

```
git config core.hooksPath .githooks
```

CLAUDE.md has the rules of the project: how to write, how to name branches and commits, and the design rules of the app.

The invoice version

Billhound began as a web app that checks supplier invoices. That project is now called Kelvora and lives at https://github.com/Juanpacol/kelvora with all its history.
