FROM rust:latest
USER 1000:1000
ENV HOME=/source

WORKDIR /source

RUN cargo install wasm-pack
RUN rustup target add wasm32-unknown-unknown
