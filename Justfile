fix:
    cargo clippy \
        --broken-code \
        --fix \
        --allow-dirty \
        --allow-staged \
        --allow-no-vcs \
        --verbose \
        -- -Aclippy::all \
        -Aclippy::pedantic \
        -Aclippy::nursery


fmt:
    cargo fmt
