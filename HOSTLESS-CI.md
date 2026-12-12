# Deploy a prebuilt Merzah image on Hostless

Use this fallback if building the Dockerfile directly on Hostless exceeds its
30-minute execution limit. GitHub Actions builds exactly the existing runtime
image using GitHub's standard Linux runner; Hostless only pulls that image and
runs it. No application logic, database schema, OAuth configuration, or runtime
environment variables change.

1. Add `.github/workflows/hostless-image.yml` to `main`, then open **Actions →
   Build Merzah for Hostless**. Wait for the build and image publication.
2. In the GitHub repository's **Packages**, open the `merzah` container package,
   go to its settings, and make it public **only if you want to publish the built
   image from this public source repository**. GHCR packages are private on
   first publication; anonymous image pulls require public visibility. GitHub does not
   support making a public container package private again. No
   application secrets should be added to the Dockerfile or build arguments.
   Re-run failed jobs so the workflow creates the `hostless-deploy` branch.
3. In the existing Hostless app, open **Settings → General**. Select
   `hostless-deploy` as **Deploy Branch**, **Docker** as **Build System**,
   `/` as working/build context directory, and `Dockerfile` as Dockerfile
   Path. Retain the existing environment variables, domain, port and health
   check. Remove a custom build or post-build command only if it duplicates
   compilation (do not remove necessary finite migrations). A custom start
   command is not needed; the original image CMD binds to the provided PORT.
4. Save & deploy. Confirm the new deployment uses the generated branch.
   Inspect the deployment output, then verify homepage, login, countdown/maps
   and other normal site flows using your configured database.

Every subsequent main push builds and publishes a digest-pinned image before
changing `hostless-deploy`. This workflow only pushes the generated deployment branch, not main. If Hostless does not auto-deploy the branch update, manually deploy
its latest commit. Failed builds or private images do not change the generated
branch. Roll back using Hostless's existing deployment history.

The public repo's standard Actions runners and public container images are
currently free. Build time on Actions is separate from Hostless's limits.
Hostless still has to pull/export the image and start a healthy app; this does
not increase its runtime CPU or RAM plan, or guarantee a working external DB.
Confirm that Hostless can pull the GHCR image when deploying; this workflow
has not been run on your account yet.

Docs: [Hostless app configuration](https://docs.hostless.cloud/app/configurations),
[GitHub runner specs](https://docs.github.com/en/actions/reference/runners/github-hosted-runners),
[GHCR visibility](https://docs.github.com/en/packages/learn-github-packages/configuring-a-packages-access-control-and-visibility).
