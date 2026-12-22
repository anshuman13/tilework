#!/bin/sh
# Everything a pull request is checked with. Needs JAVA_HOME (17) and ANDROID_HOME.
set -e
cd "$(dirname "$0")"

./gradlew detekt :tilework:apiCheck :tilework:lintDebug :gallery:lintDebug \
    :tilework:testDebugUnitTest :gallery:testDebugUnitTest :tilework:dokkaGenerate

# On its own: Gradle looks for the published library before it runs a task of the sample.
./gradlew :tilework:publish

# assembleRelease is minified, which shows that the library needs no R8 rules of its own.
./gradlew :sample:lintDebug :sample:testDebugUnitTest :sample:assembleRelease
