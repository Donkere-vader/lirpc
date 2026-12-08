ci:
    cargo build --all-features
    cargo build --examples
    cargo clippy --all--features -- -D warnings
    cargo clippy --examples -- -D warnings
    cargo test

push flags='':
    git push -u github $(git branch --show-current) {{flags}}
    git push -u origin $(git branch --show-current) {{flags}}

codegen-example-libs:
    cargo run --bin lirpc -- codegen rust client_examples/auth/api_spec.json client_examples/auth/auth_lib --overwrite -o "lirpc_rs_client_source_override={ path = \"../../../lirpc_rs_client\" }"
    cargo run --bin lirpc -- codegen rust client_examples/greeter/api_spec.json client_examples/greeter/greeter_lib --overwrite -o "lirpc_rs_client_source_override={ path = \"../../../lirpc_rs_client\" }"
    cargo run --bin lirpc -- codegen rust client_examples/with_app_state/api_spec.json client_examples/with_app_state/with_app_state_lib --overwrite -o "lirpc_rs_client_source_override={ path = \"../../../lirpc_rs_client\" }"

publish-dry-run:
    just ci
    cargo publish -p lirpc_macros --dry-run
    cargo publish -p lirpc --dry-run
    cargo publish -p lirpc_rs_codegen --dry-run
    cargo publish -p lirpc_cli --dry-run
    cargo publish -p lirpc_rs_client --dry-run

make-release version:
    exit $(git diff | wc -l) # assert that there are no uncommitted changes
    cargo release version {{version}} --execute --no-confirm
    git add .
    git commit -m "Release v{{version}}"
    git tag v{{version}}
