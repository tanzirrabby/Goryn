package main

import (
	"context"
	"net/http"
	"os"
	"os/signal"
	"syscall"
	"time"

	"github.com/example/goryn/go-gateway/internal/config"
	"github.com/example/goryn/go-gateway/internal/handlers"
	"github.com/example/goryn/go-gateway/internal/middleware"
	"github.com/example/goryn/go-gateway/internal/observability"
	"github.com/rs/zerolog"
	"github.com/rs/zerolog/log"
	"go.opentelemetry.io/contrib/instrumentation/net/http/otelhttp"
)

func chain(h http.Handler, middlewareFns ...func(http.Handler) http.Handler) http.Handler {
	for i := len(middlewareFns) - 1; i >= 0; i-- {
		h = middlewareFns[i](h)
	}
	return h
}

func main() {
	cfg := config.Load()
	zerolog.TimeFieldFormat = time.RFC3339Nano
	log.Logger = log.Output(zerolog.ConsoleWriter{Out: os.Stdout, NoColor: true})

	shutdown, err := observability.Init(context.Background(), cfg.ServiceName, cfg.OTLPEndpoint)
	if err != nil {
		log.Fatal().Err(err).Msg("failed to initialize otel")
	}
	defer shutdown(context.Background())

	api := handlers.New()
	mux := http.NewServeMux()
	mux.HandleFunc("GET /healthz", api.Healthz)
	mux.Handle("GET /metrics", handlers.Metrics())
	mux.HandleFunc("GET /v1/users/{id}", api.GetUser)

	secured := chain(
		otelhttp.NewHandler(mux, "gateway"),
		middleware.Logger(log.Logger),
		middleware.RateLimit(cfg.RateLimitPerSec),
		middleware.JWT(cfg.JWTSecret),
	)

	srv := &http.Server{Addr: cfg.HTTPAddr, Handler: secured}

	go func() {
		log.Info().Str("addr", cfg.HTTPAddr).Msg("gateway started")
		if err := srv.ListenAndServe(); err != nil && err != http.ErrServerClosed {
			log.Fatal().Err(err).Msg("server crashed")
		}
	}()

	stop := make(chan os.Signal, 1)
	signal.Notify(stop, syscall.SIGINT, syscall.SIGTERM)
	<-stop

	ctx, cancel := context.WithTimeout(context.Background(), 10*time.Second)
	defer cancel()
	if err := srv.Shutdown(ctx); err != nil {
		log.Error().Err(err).Msg("graceful shutdown failed")
	}
}
