# Security policy

Only the latest release gets security fixes.

## Report a vulnerability

Open the **Security** tab of this repository and choose **Report a vulnerability**. Please do not open a public issue for a security problem.

Say which version and system you use, what you did, and what happened.

## What counts

- A file next to the app, or on the computer being checked, that makes the app run other code.
- The app sending anything over the network.
- The app changing or deleting something on the computer. It only writes its report and settings, a marker of the running test, and temporary files during the tests.
- Something in the name of a part that runs as code when the `.html` report is opened.

## Known

- The app is not signed, so Windows warns before it opens.
- The report contains the name of the computer and its parts.
