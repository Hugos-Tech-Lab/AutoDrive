FROM node:26-slim AS build

WORKDIR /app

COPY auto-drive-web/package*.json ./

RUN npm ci && npm install --no-save @rolldown/binding-linux-x64-gnu lightningcss-linux-x64-gnu

COPY auto-drive-web/ .

# The generated C header, shown on the site (the $sdk-c alias in svelte.config.js).
COPY auto-drive-sdk-c/the_beginner_car_wasm_protocol.h /auto-drive-sdk-c/

RUN npm run build


FROM nginx:alpine AS production

COPY --from=build /app/dist /usr/share/nginx/html
COPY --from=build /app/nginx.conf /etc/nginx/conf.d/default.conf

EXPOSE 80

CMD ["nginx", "-g", "daemon off;"]
