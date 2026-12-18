FROM node:20-alpine
WORKDIR /app

COPY package.json ./
RUN npm install --omit=dev

COPY *.js ./
COPY keys ./keys

EXPOSE 3000
CMD ["node", "server.js"]
