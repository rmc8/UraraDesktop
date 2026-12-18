# Build and serve the SvelteKit frontend as a static browser preview.
# Note: sign-in and AT Protocol calls live in the Tauri Rust backend, so this
# image serves the UI preview without the desktop backend.
FROM node:24-alpine AS build
WORKDIR /app

RUN npm install -g pnpm@12.29.0

COPY package.json pnpm-lock.yaml ./
RUN pnpm install --frozen-lockfile

COPY . .
ARG PUBLIC_KLIPY_API_KEY=
ENV PUBLIC_KLIPY_API_KEY=${PUBLIC_KLIPY_API_KEY}
RUN pnpm build

FROM nginx:alpine
COPY docker/nginx.conf /etc/nginx/conf.d/default.conf
COPY --from=build /app/build /usr/share/nginx/html
EXPOSE 80
