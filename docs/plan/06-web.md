Block 6: Web app

Delivers

The web app in Spanish and English. An analyst can log in, upload an invoice, see the flags, correct a misread field and approve or reject.

Owns

All of app/web/, including its own package.json and lock file. No other block edits this folder.

Depends on

Only contracts/openapi.json from block 1. You do not need Rust or AWS until the last step, because the app has its own fake API client.

The last step needs the deployed API from block 3 and the login from block 7.

Gives others

A static build in app/web/dist, made with npm run build. Block 7 publishes it with Amplify.

It reads four settings when it is built: VITE_API_URL, VITE_COGNITO_AUTHORITY, VITE_COGNITO_CLIENT_ID and VITE_COGNITO_DOMAIN. Without VITE_API_URL, it uses the fake client.

Steps

AB#294: Add web app with typed fake API

Create the app with Vite, React 19 and TypeScript 5. Stay on TypeScript 5, because openapi-typescript 7 needs it. Generate the types from openapi.json and commit them.

Write one client interface with two versions, one that calls the API and one that keeps sample data in memory. The samples cover every status and every flag. In the fake, an uploaded invoice moves to InReview after a few seconds.

When openapi.json changes, run npm run types. The tests fail if the types are out of date.

AB#295: Add Spanish and English texts

Keep the texts in two typed files, one for each language, so a missing text fails the build. No translation library is needed.

Start with the browser language, add a switch and remember the choice. Format dates and amounts with the built-in Intl tools. Amounts arrive in hundredths.

AB#296: Show the invoice list

Show the supplier, number, total, status and flags, with a status filter. Show the file name while there is no supplier yet. Refresh every few seconds while an invoice is Pending, for up to an hour.

If an invoice has been Pending for more than an hour, say that it is taking longer than normal and suggest uploading it again. Use the created time, so no new status is needed.

Include the empty, loading and error states. Translate error codes from the API and never show raw errors.

AB#297: Upload an invoice PDF

Ask the API for an upload URL, then send the file straight to it with PUT. Accept only PDF files up to 10 MB. Show the PDF on screen before sending it, so the analyst can see it is the right file. Do not send the login token to S3.

If the upload fails, tell the user and let them start again. That creates a new invoice.

Step 5: Review an invoice and decide

Show the invoice data, a link to the PDF, and each flag in plain words with the reason: the matching invoice, the previous account or the median. A flag is a warning, so never call it fraud.

Approve and Reject both ask for confirmation, with an optional note. After the decision, show who decided and when. If the API returns wrong_status, reload the invoice and explain that it was already decided.

Send the data on the screen with the decision. If the API returns conflict, reload the invoice, show what changed and ask the analyst to decide again.

For a Failed invoice, show the reason and suggest uploading it again. Show invoice text as plain text only, never as HTML.

Step 6: Let the analyst correct a misread field

Let the analyst edit the invoice data next to the PDF while it is InReview. After saving, show the new flags. If the API returns conflict, reload the invoice and explain that someone else changed it. Mark each corrected field with the value the model read, who changed it and when.

Step 7: Log in with Cognito

Use the Cognito login page with the authorization code flow and PKCE, through the react-oidc-context library. Send the access token to the API, not the ID token, because the API reads the username from it.

Add lang=es or lang=en to the login address, so the login page uses the language of the app.

Ask the user to log in again when the API returns unauthorized. The fake client skips the login.

Done when

Tests cover the list, the upload, a correction, both decisions, a decision that was already made, and the language switch. The app works with a keyboard and on a phone screen.

With the fake client, a person can do the full flow in both languages without AWS. With the settings filled in, the same flow works on the deployed API.

```
cd app/web
npm ci
npm test
npm run build
npm run dev
```
