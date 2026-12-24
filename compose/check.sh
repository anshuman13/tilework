#!/bin/sh
# Everything a pull request is checked with. Needs Bun, JAVA_HOME (17) and ANDROID_HOME;
# where they are not set, it takes the ones Homebrew installs on a Mac.
set -e
brew=${HOMEBREW_PREFIX:-/opt/homebrew}
java=$brew/opt/openjdk@17/libexec/openjdk.jdk/Contents/Home
android=$brew/share/android-commandlinetools
if [ -z "$JAVA_HOME" ] && [ -d "$java" ]; then export JAVA_HOME="$java"; fi
if [ -z "$ANDROID_HOME" ] && [ -d "$android" ]; then export ANDROID_HOME="$android"; fi
: "${JAVA_HOME:?is not set, point it to a JDK 17}"
: "${ANDROID_HOME:?is not set, point it to the Android SDK}"
cd "$(dirname "$0")"

# No other project by name, no home folders and no net addresses.
leaks() { ! git grep --untracked -nIiE "$@"; }
leaks 'agent[v]iew|tilework-gp[u]i|n8[n]' -- . ':!NOTICES'
leaks '/(Users|home)/[a-z]|(^|[^0-9.])([0-9]{1,3}\.){3}[0-9]{1,3}([^0-9.]|$)|\.ts\.net'

# Builds the site, then looks for busy pages, broken links, repeated sentences and pages wider than a phone.
bun test --timeout 60000 site

./gradlew detekt :tilework:apiCheck :tilework:lintDebug :gallery:lintDebug \
    :tilework:testDebugUnitTest :tilework:dokkaGenerate

# Draws the gallery and compares it with gallery/pictures.
./gradlew :gallery:recordRoborazziDebug -PcomparePictures

# On its own: Gradle looks for the published library before it runs a task of the sample.
./gradlew :tilework:publish

# assembleRelease is minified, which shows that the library needs no R8 rules of its own.
./gradlew :sample:lintDebug :sample:testDebugUnitTest :sample:assembleRelease
