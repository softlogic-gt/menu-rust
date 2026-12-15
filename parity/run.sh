#!/usr/bin/env sh
# Regenerates parity/fixtures from the PHP package, inside Docker.
# Usage: parity/run.sh [case ...]
set -eu

dir=$(cd "$(dirname "$0")" && pwd)

docker run --rm \
    --user "$(id -u):$(id -g)" \
    --env COMPOSER_HOME=/tmp/composer \
    --volume "$dir":/parity \
    --workdir /parity \
    composer:2 \
    sh -c 'composer install --quiet --no-interaction --no-progress ${PARITY_COMPOSER_FLAGS:-} && php generate.php "$@"' -- "$@"
