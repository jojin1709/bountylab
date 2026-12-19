FROM nginx:1.27-alpine

COPY nginx.conf /etc/nginx/nginx.conf

# Public site, customer files, backups and private data.
RUN mkdir -p /app/public /app/files /app/backup /app/private \
    && printf '<!doctype html><title>EdgeFiles</title><h1>EdgeFiles</h1><p>Static hosting behind nginx.</p><p>API: <code>/api/</code> · files: <code>/files/readme.txt</code></p>' > /app/public/index.html \
    && printf 'thanks for using EdgeFiles\n' > /app/files/readme.txt \
    && printf -- '-- Postgres dump (fictional)\nCREATE TABLE users(id int);\n-- internal: FLAG(ng1nx_4ut01nd3x_l34ks_b4ckups)\n' > /app/backup/db-backup.sql \
    && printf 'FLAG(ng1nx_4l14s_tr4v3rs4l_r34ds_4nyth1ng)\n' > /app/private/alias-flag.txt \
    && printf 'FLAG(ng1nx_x_4cc3l_r3d1r3ct_1nt3rn4l_byp4ss)\n' > /app/private/accel-flag.txt

EXPOSE 80
