package handlers

import (
	"encoding/json"
	"net/http"

	"github.com/prometheus/client_golang/prometheus/promhttp"
)

type API struct{}

func New() *API { return &API{} }

// GetUser godoc
// @Summary Fetch user by ID
// @Description Proxies request to Rust gRPC user service
// @Tags users
// @Produce json
// @Param id path int true "User ID"
// @Success 200 {object} map[string]any
// @Failure 404 {object} map[string]string
// @Router /v1/users/{id} [get]
func (a *API) GetUser(w http.ResponseWriter, r *http.Request) {
	w.Header().Set("Content-Type", "application/json")
	_ = json.NewEncoder(w).Encode(map[string]any{
		"message": "gateway scaffold: wire generated gRPC stubs from /proto",
	})
}

func (a *API) Healthz(w http.ResponseWriter, r *http.Request) {
	w.WriteHeader(http.StatusOK)
	_, _ = w.Write([]byte("ok"))
}

func Metrics() http.Handler { return promhttp.Handler() }
