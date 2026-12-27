Experiments

These tests answer the open questions of the design, one at a time and in order. Each one is a small pull request. Write its result here before starting the next one, also when it fails.

Rules for every experiment

Write what you expect before you start. Use invented messages only. The test app shows how many messages arrived and when, but never saves their text or writes it to a log.

An emulator is good for trying the code. A result only counts on a real phone, because brands change how Android treats closed apps.

1. Does the message arrive

Build an app with an assist screen, a receiver for text messages and a counter. Choose it as the assistant in the phone settings, because Android does not let an app ask for this role by itself.

On an emulator, send a message with this command.

```
adb emu sms send 3001234567 "Your package is waiting"
```

On a real phone, send it from another phone. Try with the app open, closed from the recent apps, after a restart, in battery saving mode, and after Force stop in the settings.

Use Android 10, a recent version and Android 17. Note the brand, the version, the seconds until the message arrived and whether it arrived at all.

On Android 17, also send an invented message with a code. Android delays these messages by three hours for most apps. Its guide exempts the default SMS assistant app, but does not say if that is the assistant role.

Send a chat message (RCS) from Google Messages too. We expect the app not to see it, because it is not a text message. If so, the app must tell the user.

It passes if normal messages arrive in less than 10 seconds with the app closed and after a restart, on every phone. If it fails, stop and review the design.

2. Does Google accept it

Google Play allows text message permissions for the default assistant, after a review. There are temporary exceptions for spam detection and for fraudulent messages. The second one asks for a proven record of protecting users.

Ask Google with the result of the first experiment. Its public page does not say if an app on a private test track needs the same approval, so ask that too.

3. Do the rules and the classifier work

Start with the rules in the domain module, which need no phone. Then train the simplest classifier and compare both with real messages they have never seen. Keep those messages outside this repository.

Count the fraud that was missed and the honest messages that were marked, in Spanish and in English. Agree on the limits before you look at the result.

4. Is Gemma worth it

Compare Gemma 3 1B and Gemma 4 E2B on a powerful phone and on a cheaper one. Measure the loading time, the speed, the memory and the battery, and read the answers in Spanish.

Sources

Read in December 2026.

Android 17, changes for all apps:
https://developer.android.com/about/versions/17/behavior-changes-all

Android 17, changes for apps that target it:
https://developer.android.com/about/versions/17/behavior-changes-17

Android, permissions of each role:
https://android.googlesource.com/platform/packages/modules/Permission/+/refs/heads/main/PermissionController/res/xml/roles.xml

Android, emulator commands:
https://developer.android.com/studio/run/emulator-console

Android, architecture recommendations:
https://developer.android.com/topic/architecture/recommendations

Android, modules:
https://developer.android.com/topic/modularization/patterns

Google Play, access to messages:
https://support.google.com/googleplay/android-developer/answer/10208820?hl=en
