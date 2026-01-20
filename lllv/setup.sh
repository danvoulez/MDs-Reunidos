#!/bin/bash
# Setup script for macOS Remote Observability System
# Usage: ./setup.sh [server|agent]

set -e

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

print_info() {
    echo -e "${BLUE}ℹ️  $1${NC}"
}

print_success() {
    echo -e "${GREEN}✅ $1${NC}"
}

print_warning() {
    echo -e "${YELLOW}⚠️  $1${NC}"
}

print_error() {
    echo -e "${RED}❌ $1${NC}"
}

print_banner() {
    echo -e "${BLUE}"
    echo "╔════════════════════════════════════════════════════════════╗"
    echo "║     macOS Remote Observability System - Setup Script      ║"
    echo "║                    Version 0.1.0                           ║"
    echo "╚════════════════════════════════════════════════════════════╝"
    echo -e "${NC}"
}

check_rust() {
    print_info "Checking for Rust installation..."
    if ! command -v cargo &> /dev/null; then
        print_error "Rust is not installed!"
        echo ""
        echo "Install Rust with:"
        echo "  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
        exit 1
    fi
    print_success "Rust is installed: $(rustc --version)"
}

check_protoc() {
    print_info "Checking for protoc (Protocol Buffers compiler)..."
    if ! command -v protoc &> /dev/null; then
        print_warning "protoc not found. Installing..."

        if [[ "$OSTYPE" == "darwin"* ]]; then
            # macOS
            if command -v brew &> /dev/null; then
                brew install protobuf
                print_success "protoc installed via Homebrew"
            else
                print_error "Homebrew not found. Please install protoc manually:"
                echo "  https://grpc.io/docs/protoc-installation/"
                exit 1
            fi
        elif [[ "$OSTYPE" == "linux-gnu"* ]]; then
            # Linux
            if command -v apt-get &> /dev/null; then
                sudo apt-get update
                sudo apt-get install -y protobuf-compiler
                print_success "protoc installed via apt"
            else
                print_error "Package manager not supported. Please install protoc manually:"
                echo "  https://grpc.io/docs/protoc-installation/"
                exit 1
            fi
        fi
    else
        print_success "protoc is installed: $(protoc --version)"
    fi
}

build_project() {
    print_info "Building project in release mode..."
    cargo build --release
    print_success "Build completed!"
}

setup_server() {
    print_info "Setting up server..."

    # Create config directory
    mkdir -p ~/.config/macos-observability

    # Generate default config if not exists
    if [ ! -f ~/.config/macos-observability/server.toml ]; then
        ./target/release/macos-server --generate-config
        mv server.toml ~/.config/macos-observability/
        print_success "Generated server config at ~/.config/macos-observability/server.toml"
    else
        print_warning "Server config already exists, skipping generation"
    fi

    # Copy binary to /usr/local/bin
    print_info "Installing server binary to /usr/local/bin..."
    sudo cp target/release/macos-server /usr/local/bin/
    print_success "Server binary installed"

    # Create systemd service (Linux) or launchd plist (macOS)
    if [[ "$OSTYPE" == "linux-gnu"* ]]; then
        print_info "Creating systemd service..."
        cat > /tmp/macos-server.service <<EOF
[Unit]
Description=macOS Remote Observability Server
After=network.target

[Service]
Type=simple
ExecStart=/usr/local/bin/macos-server -c $HOME/.config/macos-observability/server.toml
Restart=always
RestartSec=5

[Install]
WantedBy=multi-user.target
EOF
        sudo mv /tmp/macos-server.service /etc/systemd/system/
        sudo systemctl daemon-reload
        print_success "Systemd service created"
        echo ""
        echo "To start the server:"
        echo "  sudo systemctl start macos-server"
        echo "  sudo systemctl enable macos-server"
    elif [[ "$OSTYPE" == "darwin"* ]]; then
        print_info "Creating launchd plist..."
        cat > ~/Library/LaunchAgents/com.macos.server.plist <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>com.macos.server</string>
    <key>ProgramArguments</key>
    <array>
        <string>/usr/local/bin/macos-server</string>
        <string>-c</string>
        <string>$HOME/.config/macos-observability/server.toml</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <true/>
</dict>
</plist>
EOF
        print_success "Launchd plist created"
        echo ""
        echo "To start the server:"
        echo "  launchctl load ~/Library/LaunchAgents/com.macos.server.plist"
    fi

    print_success "Server setup complete!"
    echo ""
    echo "Next steps:"
    echo "  1. Edit config: nano ~/.config/macos-observability/server.toml"
    echo "  2. Start the server (see commands above)"
    echo "  3. Test: curl http://localhost:8080/health"
}

setup_agent() {
    print_info "Setting up agent..."

    # Create config directory
    mkdir -p ~/.config/macos-observability

    # Generate default config if not exists
    if [ ! -f ~/.config/macos-observability/agent.toml ]; then
        ./target/release/macos-agent --generate-config
        mv agent.toml ~/.config/macos-observability/
        print_success "Generated agent config at ~/.config/macos-observability/agent.toml"

        print_warning "IMPORTANT: Edit agent.toml and set the correct server_endpoint!"
        echo "  nano ~/.config/macos-observability/agent.toml"
    else
        print_warning "Agent config already exists, skipping generation"
    fi

    # Copy binary to /usr/local/bin
    print_info "Installing agent binary to /usr/local/bin..."
    sudo cp target/release/macos-agent /usr/local/bin/
    print_success "Agent binary installed"

    # Create launchd plist (macOS only)
    if [[ "$OSTYPE" == "darwin"* ]]; then
        print_info "Creating launchd plist..."
        cat > ~/Library/LaunchAgents/com.macos.agent.plist <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>com.macos.agent</string>
    <key>ProgramArguments</key>
    <array>
        <string>/usr/local/bin/macos-agent</string>
        <string>-c</string>
        <string>$HOME/.config/macos-observability/agent.toml</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <true/>
</dict>
</plist>
EOF
        print_success "Launchd plist created"
        echo ""
        echo "To start the agent:"
        echo "  launchctl load ~/Library/LaunchAgents/com.macos.agent.plist"
    fi

    print_success "Agent setup complete!"
    echo ""
    echo "Next steps:"
    echo "  1. Edit config: nano ~/.config/macos-observability/agent.toml"
    echo "  2. Set server_endpoint to your server's IP"
    echo "  3. Start the agent (see command above)"
}

show_help() {
    echo "Usage: ./setup.sh [server|agent|both]"
    echo ""
    echo "Commands:"
    echo "  server   - Setup the central server"
    echo "  agent    - Setup the macOS agent"
    echo "  both     - Setup both server and agent"
    echo "  help     - Show this help message"
    echo ""
    echo "Examples:"
    echo "  ./setup.sh server    # Setup server on Linux/macOS"
    echo "  ./setup.sh agent     # Setup agent on Mac mini"
    echo "  ./setup.sh both      # Setup both (for testing on same machine)"
}

main() {
    print_banner

    if [ $# -eq 0 ]; then
        print_error "No command specified"
        show_help
        exit 1
    fi

    COMMAND=$1

    case $COMMAND in
        server)
            check_rust
            check_protoc
            build_project
            setup_server
            ;;
        agent)
            check_rust
            check_protoc
            build_project
            setup_agent
            ;;
        both)
            check_rust
            check_protoc
            build_project
            setup_server
            setup_agent
            ;;
        help)
            show_help
            ;;
        *)
            print_error "Unknown command: $COMMAND"
            show_help
            exit 1
            ;;
    esac
}

main "$@"
