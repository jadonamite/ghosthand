# Multi-stage build for GHOSTHAND simulation environment
FROM rust:1.75-slim as builder
WORKDIR /app
COPY . .
RUN rustup target add wasm32-unknown-unknown
RUN cargo build --release --target wasm32-unknown-unknown

FROM node:20-slim
WORKDIR /app
COPY --from=builder /app/target/wasm32-unknown-unknown/release/*.wasm ./wasm/
COPY sdk/typescript ./sdk
RUN cd sdk && npm install && npm run build
CMD ["node", "sdk/dist/index.js"]
