package clients

import (
	"context"
	"fmt"
	"time"

	"google.golang.org/grpc"
	"google.golang.org/grpc/credentials/insecure"
)

type RustClient struct {
	conn *grpc.ClientConn
}

func NewRustClient(target string) (*RustClient, error) {
	ctx, cancel := context.WithTimeout(context.Background(), 5*time.Second)
	defer cancel()

	conn, err := grpc.DialContext(ctx, target,
		grpc.WithTransportCredentials(insecure.NewCredentials()),
		grpc.WithBlock(),
	)
	if err != nil {
		return nil, fmt.Errorf("dial rust gRPC: %w", err)
	}

	return &RustClient{conn: conn}, nil
}

func (c *RustClient) Close() error {
	return c.conn.Close()
}
