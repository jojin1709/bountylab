FROM node:22-alpine
WORKDIR /app

COPY package.json ./
RUN npm install --omit=dev

COPY *.js ./
COPY public ./public

# A private deployment secret the app must never expose, plus an empty
# plugins folder for the preview pipeline.
RUN mkdir -p /app/secret /app/plugins /app/uploads \
    && printf 'FLAG{p4th_tr4v3rs4l_0ut_0f_th3_upl04d_f0ld3r}\n' > /app/secret/flag.txt \
    && printf 'FLAG{unr3str1ct3d_upl04d_runs_c0d3}\n' > /app/secret/preview-flag.txt

# Unprivileged runtime user.
USER node

EXPOSE 8080
CMD ["node", "server.js"]
