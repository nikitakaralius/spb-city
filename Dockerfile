FROM debian:stable-slim
COPY spb-server /usr/local/bin/
ENV ADDRESS=0.0.0.0:5190
EXPOSE 5190
USER nobody
CMD ["spb-server"]
