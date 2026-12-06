FROM node:26-slim AS build

WORKDIR /workspace

COPY package*.json ./
COPY auto-drive-web/package.json ./auto-drive-web/

RUN npm ci && npm install --no-save @rolldown/binding-linux-x64-gnu lightningcss-linux-x64-gnu

COPY auto-drive-web ./auto-drive-web

RUN npm run build --workspace=auto-drive-web


FROM nginx:alpine AS production

COPY --from=build /workspace/auto-drive-web/dist /usr/share/nginx/html
COPY --from=build /workspace/auto-drive-web/nginx.conf /etc/nginx/conf.d/default.conf

EXPOSE 80

CMD ["nginx", "-g", "daemon off;"]
