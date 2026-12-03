FROM ://microsoft.com

RUN apt-get update && export DEBIAN_FRONTEND=noninteractive \
    && apt-get -y install --no-install-recommends \
    pkg-config \
    libssl-dev \
    && apt-get clean -y && rm -rf /var/lib/apt/lists/*

RUN rustup component add clippy rustfmt
