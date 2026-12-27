Billhound: design

Status

This document recommends the technology for the idea in Proposal.md. It comes from a web search in December 2026. Nothing here has been tested on a phone yet.

Summary

Billhound is a native Android app written in Kotlin with Jetpack Compose. Everything runs on the phone. There is no server in the first version.

The base app is small and does not include Gemma. It has the rules, our own classifier, the warnings and fixed explanations. This is enough to protect every user from the first minute.

The conversation is an optional download. Gemma 3 1B is the standard choice, and Gemma 4 E2B is a second option for powerful phones. Gemma runs only when the user opens a warning or shares a message.

The recommended stack is Kotlin, Jetpack Compose, LiteRT for the classifier, LiteRT-LM for Gemma, DataStore for settings and Play for On-device AI for the optional downloads.

How a message is processed

Android wakes the app when a text message arrives. The app applies simple rules and the classifier, and then stops. If there are no warning signs, nothing else happens.

If there are signs, the app shows a notification. When the user taps it, the app shows a fixed explanation at once.

If the user has downloaded Gemma, the app loads it in the meantime. Gemma then gives more detail and answers questions. When the user leaves the conversation, the app closes Gemma and frees the memory.

App and language

We recommend Kotlin and Jetpack Compose. The app depends on Android features such as the assistant role, text messages and notifications, and both model engines have a Kotlin version.

Flutter and React Native help when one app must run on several systems. Billhound is only for Android, so they would add a layer without a benefit. We found no reliable battery comparison between them.

The minimum version is Android 10, because the assistant role starts there. The LiteRT-LM guide does not state its own minimum, so we must check it.

Assistant role

The Android source code shows that the assistant role includes permission to receive and read text messages. The user keeps their messaging app.

An app can qualify with a simple assist screen or with a voice service that is always active. We recommend the screen, because it does not need a service running all day.

The same code marks this role as one that apps cannot request. The user would have to choose Billhound in the phone settings, so the app needs a clear guide with pictures. This is harder for older adults.

Basic help

When the user opens the assistant, the base app shows a simple screen with three choices: check a message, I already opened a link or shared data, and contact my bank.

The first choice uses the same rules and classifier. The other two show fixed steps written by us. None of them needs Gemma or the internet.

The app does not include a list of bank phone numbers, because an old or wrong number would be dangerous. It tells the user to use the number on their card or in the official app of the bank.

This help is in addition to the automatic check of each message. It also makes Billhound a real assistant for every user, which should support the request to Google but does not guarantee approval.

If Google rejects the assistant role

The first alternative is the exception of Google Play for spam detection. It can allow an app to receive and read text messages without being the assistant or the messaging app.

This exception is temporary and Google decides each case. It requires that reading messages is needed for the main function and that no other method exists. Google could argue that the assistant role is another method.

There is a separate exception for fraudulent text messages, but it asks for a proven record of protecting users. A new app does not have one.

With the exception, the user would accept a normal permission request instead of changing the phone settings, which is easier. The receiver, the rules, the classifier and the warnings would stay the same.

The Android 17 delay for messages with codes would probably apply in this case. The last alternative is to become the messaging app of the phone, which means building a complete one.

Receiving messages

The app declares a receiver for new text messages. Android lists this event as an exception to its background limits, so the app does not need to stay open or check the inbox repeatedly.

The receiver has about 10 seconds to finish. The rules and the classifier should need far less, so we do not need a separate system for background jobs.

Android 17 delays messages with verification codes for three hours for some apps. The documentation does not say clearly whether the assistant role avoids this delay.

Classifier

The classifier is our own machine learning model for natural language. It decides the result of each message. It is separate from Gemma and always comes inside the app.

It works in two steps. First, natural language processing cleans the text and turns words, parts of words and links into numbers. Then the machine learning model uses those numbers to estimate the risk.

Rules in Kotlin work next to it. They look for signs such as shortened links, urgent language, requests for passwords and names that do not match the link. They also provide the reasons shown to the user.

We recommend starting with a simple model, such as logistic regression over groups of letters. It is very small, fast and easy to explain. It also gives us a base to compare with.

If it makes too many mistakes, the next step is a small language model of the BERT family, compressed to less than 30 MB and run with LiteRT. We keep it only if it is clearly better on real messages.

Published examples show that the second option is realistic. MsgVerify uses a model of 17.4 MB. Another study measured an average of 43 milliseconds per message and about 5 percent of extra battery use per day.

Both examples work mainly in English. We found no ready model for fraud messages in Spanish and English, so we must train our own.

Training the classifier

Training happens on a computer with Python, not on the phone. We need real messages, fraudulent and honest, collected with permission and without personal data.

Gemma 4 can help on the computer by writing variations of those messages and suggesting labels. A person reviews every example before we use it.

The final test uses only real messages that the model has never seen. Testing with generated messages would make the results look better than they are.

Fraud changes, so we will train the classifier again from time to time. A new version is small and arrives with a normal update of the app.

Language model

Gemma is optional. It explains the result of the classifier in a conversation but cannot change it. Both versions run with LiteRT-LM, the engine that Google offers for running language models on a device.

Gemma 3 1B is the standard choice. Its file is about 584 MB. It uses the Gemma terms of Google instead of an open license, so we must review them before using it in a commercial product.

Gemma 4 E2B is the choice for powerful phones. It should give better answers, but its file is about 2.58 GB. Several sources say that its license is Apache 2.0, which allows commercial use.

We have not compared their answers in Spanish. Both must be tested with the same messages.

We would first use both versions without extra training and give them the signs that were found. Extra training, known as fine-tuning, can improve the answers but does not make the file smaller. We would consider it only if Gemma 3 1B explains badly.

Google reports 52 tokens per second for Gemma 4 E2B on Android with the graphics processor. Its chart names a Samsung S26 Ultra, a very expensive phone. A cheaper phone will be much slower.

The app should try the graphics processor first and use the main processor if that fails. We would leave the neural processor for later, because one developer guide reports crashes on some phones.

The text of a message is untrusted. Gemma has no tools, opens no links and never treats a message as instructions.

Phones that cannot run Gemma

The app offers Gemma only on phones with enough memory. For Gemma 4 E2B, we suggest starting with 8 GB or more. The limit for Gemma 3 1B must come from our tests, because we found no reliable figure.

This matters because phones under 300 US dollars were 84 percent of shipments in Latin America in 2025, according to Omdia. Many users may not be able to run Gemma 4.

Without Gemma, the user still gets the same classifier, the same warnings and explanations written by us for each sign. Only the conversation is missing.

Delivering the model

We estimate that the base app can stay under 60 MB. We have not measured it.

The user downloads Gemma with a button that shows the size first, preferably on Wi-Fi. They can delete it at any time and keep the protection.

Google Play allows 1.5 GB for each model package and 4 GB for the whole app. Gemma 3 1B fits in one package. Gemma 4 E2B does not, so we must split it, use a smaller version or download it from another place.

Some sources mention a version of Gemma 4 E2B of about 1 GB. They do not agree on whether that is the file or the memory it uses, so we must check it.

Battery

Run Gemma only while the user is looking at the screen, never when a message arrives. Keep its answers short, because one study found that energy use grows almost in line with the length of the answer.

Do not keep a service running, do not check the inbox on a timer and do not wake the phone for other work. If the battery is low, show the fixed explanation and let the user decide whether to start Gemma.

As a first target, the classifier should use less than 2 percent of the battery per day and finish in less than one second. These numbers are our own starting point, not a published standard.

Data and privacy

The text of messages does not leave the phone. The notification carries the message to the explanation screen, so the app does not need its own message database. DataStore keeps only the settings.

Without a server there are no accounts, no cloud costs and less legal risk. If the user wants to report a mistake, they choose what to send and use their own email app.

The app does not check links against an online list in the first version, because that would send data outside the phone. This means that it can miss a new fraudulent site that looks normal.

Options we rejected

Gemini Nano is already included in some phones, so it needs no download. However, it supports a limited group of phones, and Google blocks it when the app is not on the screen. It could be an extra option later.

Running Gemma for every message would be simpler, with only one model. It would load a file of more than 2 GB each time, which can take up to 10 seconds, and would use much more battery.

A model in the cloud would make the app small and work on every phone. However, it would send private messages to a server, need the internet, cost money for each use and make the approval of Google harder.

The cloud is not in the first version. It could return later for a single message, only when the user asks for it and agrees to send it. It would never check all messages.

Gemma 3 270M is smaller, at about 304 MB. We left it out because it is more limited and has a reported fault with the graphics processor.

What happens to the current code

The first version does not need the Rust backend, the React web app or the AWS services of the invoice product. We should decide what to remove only after this design is approved.

What to test first

Build a small app without a language model. Check on real phones that an app with the assistant role receives text messages when it is closed, on Android 10, a recent version and Android 17.

Next, train the simple classifier and measure both kinds of error in Spanish and English. Before building the full app, ask Google about the assistant role and the spam detection exception.

Then compare Gemma 3 1B and Gemma 4 E2B on a powerful phone and on a cheaper one. Measure the quality of the answers in Spanish, the loading time, the speed, the memory and the battery use.

Sources

We read some pages in full and others only as search summaries. Check each figure before using it in public.

Read in full or in the relevant part:

Android, background event exceptions:
https://developer.android.com/develop/background-work/background-tasks/broadcasts/broadcast-exceptions

Android, receiver time limits:
https://developer.android.com/reference/android/content/BroadcastReceiver

Android, role requirements:
https://source.android.com/docs/core/permissions/android-roles

Android source code, permissions of each role:
https://android.googlesource.com/platform/packages/modules/Permission/+/refs/heads/main/PermissionController/res/xml/roles.xml

Android 17, changes for all apps:
https://developer.android.com/about/versions/17/behavior-changes-all

Google Play, access to messages and exceptions:
https://support.google.com/googleplay/android-developer/answer/10208820?hl=en

LiteRT-LM on Android:
https://developers.google.com/edge/litert-lm/android

Google, LiteRT-LM with Gemma 4:
https://developers.googleblog.com/blazing-fast-on-device-genai-with-litert-lm/

Play for On-device AI:
https://developer.android.com/google/play/on-device-ai

Read only as search summaries:

MsgVerify:
https://www.sciencedirect.com/science/article/pii/S235271102600782X

Fraud detection study on Android:
https://www.frontiersin.org/journals/computer-science/articles/10.3389/fcomp.2026.1966180/full

Energy use and answer length:
https://arxiv.org/pdf/2607.22568

Gemma versions and license:
https://tecadmin.net/models/gemma/

Gemma 3 1B, file size:
https://huggingface.co/aoiandroid/Gemma3-1B-IT-litert-lm

Gemma 3 270M, fault with the graphics processor:
https://github.com/google-ai-edge/LiteRT-LM/issues/3280

Smaller versions of Gemma 4:
https://www.marktechpost.com/2026/06/05/google-deepmind-releases-gemma-4-qat-checkpoints-q4_0-and-a-new-mobile-format-cut-on-device-memory/
https://laurencemoroney.com/2026/08/21/small-ai-open-weights-on-device.html

Developer guide, neural processor crashes:
https://dev.to/rahul_patwa_f99f19cd1519b/gemma-4-on-android-complete-developer-guide-to-on-device-ai-f5b

Gemini Nano error codes:
https://developers.google.com/android/reference/com/google/mlkit/genai/common/GenAiException.ErrorCode

Latin American phone market:
https://telecomlead.com/smart-phone/latin-america-smartphone-market-falls-24-as-rising-prices-reshape-consumer-demand-and-brand-strategies-128874
