FROM debian:trixie-slim@sha256:353279db7fe205451ab3aaf24621c31ce51c344b72fc8a1e9e8003dc03833747
RUN --mount=type=secret,id=proxy_ca,required=true,mode=0444 \
  sed -i 's|URIs: http://|URIs: https://|g' /etc/apt/sources.list.d/debian.sources \
  && apt-get -o Acquire::https::CaInfo=/run/secrets/proxy_ca -o APT::Update::Error-Mode=any update \
  && DEBIAN_FRONTEND=noninteractive apt-get -o Acquire::https::CaInfo=/run/secrets/proxy_ca install -y --no-install-recommends gcc libc6-dev python3 \
  && rm -rf /var/lib/apt/lists/*
