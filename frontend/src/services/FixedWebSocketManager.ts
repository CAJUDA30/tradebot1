// Fixed WebSocket Manager - No More Resource Exhaustion
// Implements proper connection limits and cleanup

import { EventEmitter } from 'events';

interface ConnectionState {
  url: string;
  ws: WebSocket | null;
  status: 'connecting' | 'connected' | 'disconnected' | 'failed';
  reconnectAttempts: number;
  reconnectTimer?: NodeJS.Timeout;
  heartbeatTimer?: NodeJS.Timeout;
}

export class FixedWebSocketManager extends EventEmitter {
  private connections = new Map<string, ConnectionState>();
  private maxReconnectAttempts = 5; // Reduced from 10
  private reconnectDelay = 1000;
  private maxReconnectDelay = 30000;
  private isShuttingDown = false;
  private connectionLimit = 7; // Maximum concurrent connections (increased to support all channels)
  private activeConnections = 0;

  constructor() {
    super();
    
    // Clean up on page unload
    if (typeof window !== 'undefined') {
      window.addEventListener('beforeunload', () => {
        this.shutdown();
      });
    }
  }

  async connect(channels: string[]): Promise<void> {
    console.log(`[WS] 🚀 Connecting to ${channels.length} channels...`);
    this.isShuttingDown = false;
    
    // Limit channels to prevent resource exhaustion
    const limitedChannels = channels.slice(0, this.connectionLimit);
    
    if (channels.length > this.connectionLimit) {
      console.warn(`[WS] ⚠️ Limited connections to ${this.connectionLimit} channels`);
    }
    
    // Connect sequentially, not all at once
    for (const channel of limitedChannels) {
      if (this.activeConnections >= this.connectionLimit) {
        console.warn(`[WS] ⚠️ Connection limit reached, skipping ${channel}`);
        continue;
      }
      
      await this.connectToChannel(channel);
      // Small delay between connections to avoid overwhelming browser
      await new Promise(resolve => setTimeout(resolve, 100));
    }
  }

  private async connectToChannel(channel: string): Promise<void> {
    // Check if already connecting/connected
    const existing = this.connections.get(channel);
    if (existing) {
      if (existing.status === 'connected') {
        console.log(`[WS] ✅ ${channel} already connected, skipping`);
        return;
      }
      if (existing.status === 'connecting') {
        console.log(`[WS] ⏳ ${channel} already connecting, skipping`);
        return;
      }
    }
    
    // Clean up any existing connection first
    this.cleanupChannel(channel);
    
    const baseUrl = process.env.NEXT_PUBLIC_WS_URL || 'ws://localhost:8080';
    const url = `${baseUrl}/ws/${channel}`;
    
    const state: ConnectionState = {
      url,
      ws: null,
      status: 'connecting',
      reconnectAttempts: 0,
    };
    
    this.connections.set(channel, state);
    
    try {
      await this.createConnection(channel, state);
    } catch (error) {
      console.error(`[WS] ❌ Failed to connect ${channel}:`, error);
      state.status = 'failed';
    }
  }

  private createConnection(channel: string, state: ConnectionState): Promise<void> {
    return new Promise((resolve, reject) => {
      try {
        console.log(`[WS] 🔌 Connecting to ${channel}...`);
        
        const ws = new WebSocket(state.url);
        state.ws = ws;
        this.activeConnections++;
        
        const connectionTimeout = setTimeout(() => {
          if (ws.readyState !== WebSocket.OPEN) {
            console.error(`[WS] ⏱️ Connection timeout for ${channel}`);
            ws.close();
            reject(new Error('Connection timeout'));
          }
        }, 5000);
        
        ws.onopen = () => {
          clearTimeout(connectionTimeout);
          console.log(`[WS] ✅ Connected: ${channel}`);
          state.status = 'connected';
          state.reconnectAttempts = 0;
          this.startHeartbeat(channel, state);
          this.emit(`${channel}:connected`);
          resolve();
        };
        
        ws.onmessage = (event) => {
          try {
            const data = JSON.parse(event.data);
            this.emit(channel, data);
            this.emit(`${channel}:message`, data);
          } catch (error) {
            console.error(`[WS] Parse error on ${channel}:`, error);
          }
        };
        
        ws.onerror = (error) => {
          clearTimeout(connectionTimeout);
          console.error(`[WS] ❌ Error on ${channel}`);
          this.emit(`${channel}:error`, error);
        };
        
        ws.onclose = (event) => {
          clearTimeout(connectionTimeout);
          this.activeConnections--;
          console.log(`[WS] 🔌 Closed ${channel} (code: ${event.code})`);
          state.status = 'disconnected';
          this.stopHeartbeat(state);
          this.emit(`${channel}:disconnected`);
          
          // Only reconnect if not shutting down and not too many attempts
          if (!this.isShuttingDown && state.reconnectAttempts < this.maxReconnectAttempts) {
            this.scheduleReconnect(channel, state);
          } else if (state.reconnectAttempts >= this.maxReconnectAttempts) {
            console.error(`[WS] 🛑 Max reconnect attempts reached for ${channel}`);
            state.status = 'failed';
            this.emit(`${channel}:failed`);
          }
        };
      } catch (error) {
        this.activeConnections--;
        console.error(`[WS] Failed to create WebSocket for ${channel}:`, error);
        reject(error);
      }
    });
  }

  private scheduleReconnect(channel: string, state: ConnectionState): void {
    if (state.reconnectTimer) {
      clearTimeout(state.reconnectTimer);
    }
    
    state.reconnectAttempts++;
    const delay = Math.min(
      this.reconnectDelay * Math.pow(2, state.reconnectAttempts - 1),
      this.maxReconnectDelay
    );
    
    console.log(`[WS] 🔄 Reconnecting ${channel} in ${delay}ms (attempt ${state.reconnectAttempts}/${this.maxReconnectAttempts})`);
    
    state.reconnectTimer = setTimeout(() => {
      if (!this.isShuttingDown && this.activeConnections < this.connectionLimit) {
        this.createConnection(channel, state).catch(error => {
          console.error(`[WS] Reconnection failed for ${channel}:`, error);
        });
      }
    }, delay);
  }

  private startHeartbeat(channel: string, state: ConnectionState): void {
    this.stopHeartbeat(state);
    
    state.heartbeatTimer = setInterval(() => {
      if (state.ws && state.ws.readyState === WebSocket.OPEN) {
        state.ws.send(JSON.stringify({ type: 'ping', timestamp: Date.now() }));
      }
    }, 30000);
  }

  private stopHeartbeat(state: ConnectionState): void {
    if (state.heartbeatTimer) {
      clearInterval(state.heartbeatTimer);
      state.heartbeatTimer = undefined;
    }
  }

  private cleanupChannel(channel: string): void {
    const state = this.connections.get(channel);
    if (!state) return;
    
    // Stop timers
    this.stopHeartbeat(state);
    if (state.reconnectTimer) {
      clearTimeout(state.reconnectTimer);
      state.reconnectTimer = undefined;
    }
    
    // Close WebSocket
    if (state.ws) {
      if (state.ws.readyState === WebSocket.OPEN || state.ws.readyState === WebSocket.CONNECTING) {
        this.activeConnections--;
      }
      state.ws.close();
      state.ws = null;
    }
    
    this.connections.delete(channel);
  }

  public send(channel: string, data: any): boolean {
    const state = this.connections.get(channel);
    if (state?.ws && state.ws.readyState === WebSocket.OPEN) {
      state.ws.send(JSON.stringify(data));
      return true;
    }
    return false;
  }

  public disconnect(channel?: string): void {
    if (channel) {
      console.log(`[WS] Disconnecting ${channel}`);
      this.cleanupChannel(channel);
    } else {
      this.shutdown();
    }
  }

  public shutdown(): void {
    console.log('[WS] 🛑 Shutting down all connections...');
    this.isShuttingDown = true;
    
    // Clean up all connections
    for (const channel of this.connections.keys()) {
      this.cleanupChannel(channel);
    }
    
    this.connections.clear();
    this.activeConnections = 0;
    console.log('[WS] ✅ All connections closed');
  }

  public getStatus(channel?: string): any {
    if (channel) {
      const state = this.connections.get(channel);
      return {
        connected: state?.status === 'connected',
        status: state?.status || 'disconnected',
        reconnectAttempts: state?.reconnectAttempts || 0,
      };
    }
    
    const status: any = {};
    for (const [ch, state] of this.connections.entries()) {
      status[ch] = {
        connected: state.status === 'connected',
        status: state.status,
        reconnectAttempts: state.reconnectAttempts,
      };
    }
    return status;
  }

  public isConnected(channel?: string): boolean {
    if (channel) {
      return this.connections.get(channel)?.status === 'connected';
    }
    
    for (const state of this.connections.values()) {
      if (state.status === 'connected') {
        return true;
      }
    }
    return false;
  }

  public getMetrics() {
    return {
      activeConnections: this.activeConnections,
      totalConnections: this.connections.size,
      connectionLimit: this.connectionLimit,
      isShuttingDown: this.isShuttingDown,
    };
  }

  public subscribe(event: string, callback: (data: any) => void): () => void {
    this.on(event, callback);
    return () => {
      this.off(event, callback);
    };
  }
}

// Export singleton instance
export const wsManager = new FixedWebSocketManager();
export default wsManager;

