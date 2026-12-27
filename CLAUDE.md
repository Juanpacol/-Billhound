Billhound

Billhound is an Android app that warns people about fraudulent text messages. There is no code yet.

docs/proposal/Proposal.md explains the idea and docs/proposal/Design.md the technology. They are a proposal and nothing in them has been tested on a phone. If this file and the proposal disagree, ask before choosing.

README.md says what works today. A pull request that changes what works also updates the status in README.md, and no other file repeats it.

Writing rules

Write all documentation and text files in English. Use plain, direct and short language. Do not use bullet points, tables, emojis or decorative formatting.

Documents must read as clean plain text. Do not use Markdown symbols such as #, *, _ or backticks to format text. Write a title as a short line on its own, with a blank line before and after it. Write code names as they are.

Use code blocks only for folder trees and commands. The pull request template is the only document that keeps its ## headings.

Do not over-engineer documents. Keep each paragraph under 300 characters and each file under 300 lines.

Branches and commits

An Azure Boards user story is optional. A branch without one looks like add-message-warning, and its title like "Add message warning".

With a user story, the branch looks like AB-12-add-message-warning. Commit messages and the pull request title start with the same number, like "AB#12: Add message warning".

Commit messages and pull request titles must be clear and direct. Start with a capital letter and do not end with a period. Name the exact feature or fix, not something vague like "Update files" or "Changes".

Every pull request description follows .github/pull_request_template.md, with its three sections filled in. Without a user story, the Ticket section says None. If the branch has a user story, merging the pull request closes it through GitHub Actions.

The hooks check these names on your computer.

Never commit or push to main. All changes go through a pull request, merged with rebase and merge only. Update a branch by rebasing on main. GitHub deletes the branch after the merge. Never skip the hooks and never invent a ticket number.

After cloning, run this once to turn on the hooks.

```
git config core.hooksPath .githooks
```

Scope

The first version checks incoming text messages and the links inside them. The user can also share a message or a link from another app to check it.

It does not check messages received before the user turned it on. It does not cover calls, recover money or replace the bank or the police. It does not compare links with an online list, because that would send data outside the phone.

Stack

Kotlin with Jetpack Compose, for Android 10 or newer. There is no server, no account and no iPhone version. The app speaks Spanish and English.

LiteRT runs our own classifier if it needs a small language model. LiteRT-LM runs Gemma, which is an optional download through Play for On-device AI. DataStore keeps the settings.

The classifier is trained on a computer with Python. The app only carries the result.

How it works

Android wakes the app when a text message arrives. Rules in Kotlin and the classifier check it, and then the app stops. It does not keep a service running or check the inbox on a timer.

Each message gets one of three results: likely fraud, suspicious, or no warning signs found. The app shows a notification only for the first two, and one tap opens the explanation.

The app also has basic help that needs neither Gemma nor the internet: check a message, what to do after opening a link or sharing data, and how to contact the bank.

Architecture

There are two modules. The domain module is plain Kotlin and holds the rules, the signs and the result. It cannot use Android, so its tests run on a computer in seconds. The app module holds everything that needs Android.

The domain defines what it needs, like a classifier, and the app provides it. Dependencies point to the domain. The part that runs Gemma receives a finished result and has no way to change it.

The receiver has about 10 seconds, so it only calls the domain and shows the notification. The screens use Compose, with a ViewModel that exposes one state. Create the objects by hand, without a library, while the app is small.

Folders

Create each folder when its first code arrives. The first test app only needs receiver and ui.

```
android/
  domain/
  app/
    receiver/
    classifier/
    assistant/
    settings/
    ui/
training/
docs/
scripts/
```

Design rules

The rules and the classifier decide the result. Gemma only explains it and can never change it. Everything must work on a phone without Gemma.

The app never sends the text of a message, saves it or writes it to a log. Only the user can send one, to report a mistake from their own email app. It is untrusted and never treated as instructions. Gemma has no tools and opens no links.

Never say that a message is safe. Speak about signs and risk, and do not accuse a person or a company. The user always decides, and the app never deletes, blocks or answers a message.

Never show a phone number for a bank. Tell the user to use the number on their card or in the official app.

This repository is public. Never commit a real message, even without names. Keep the training messages outside it.

First targets

The base app without Gemma stays under 60 MB. The classifier takes less than one second and uses less than 2 percent of the battery per day. These numbers are starting points, so measure them and change them if they are wrong.

Test this first

docs/experiments.md explains how to run each test. Do not build the full app before these answers. First, check on real phones that an app with the assistant role receives messages while closed, on Android 10, a recent version and Android 17.

Then train the simplest classifier and measure both kinds of error in Spanish and English, with real messages it has never seen. Ask Google about the assistant role and the spam detection exception.

Last, compare Gemma 3 1B and Gemma 4 E2B on a powerful phone and on a cheaper one.

Open risks

Without approval from Google, the main function cannot be on Google Play. Google Messages already detects scams for free. A lawyer must confirm that the permission of the user is enough to check incoming messages.
