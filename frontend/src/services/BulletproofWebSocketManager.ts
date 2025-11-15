// Bulletproof WebSocket Manager - Enterprise-Grade Reliability
// Implements: Auto-reconnect, Heartbeat, Message Queue, Fallback

interface WebSocketConfig {
  url: string;
  reconnectInterval: number;
  maxReconnectAttempts: number;
  heartbeatInterval: number;
  messageTimeout: number;
}

interface ConnectionState {
  channel: string;
  status: 'connecting' | 'connected' | 'disconnected' | 'error';
  reconnectAttempts: number;
  lastPing: number;
  lastPong: number;
  latency: number;
}

interface QueuedMessage {
  id: string;
  channel: string;
  data: any;
  timestamp: number;
  attempts: number;
}

export class BulletproofWebSocketManager {
  private connections: Map<string, WebSocket> = new Map();
  private connectionStates: Map<string, ConnectionState> = new Map();
  private messageQueues: Map<string, QueuedMessage[]> = new Map();
  private heartbeatTimers: Map<string, NodeJS.Timer> = new Map();
  private subscribers: Map<string, Set<(data: any) => void>> = new Map();
  private config: WebSocketConfig;
  private messageIdCounter = 0;
  
  // Performance metrics
  private metrics = {
    messagesReceived: 0,
    messagesSent: 0,
    reconnections: 0,
    failures: 0,
    uptime: Date.now(),
  };

  constructor(config: Partial<WebSocketConfig> = {}) {
    this.config = {
      url: config.url || 'ws://localhost:8080',
      reconnectInterval: config.reconnectInterval || 2000,
      maxReconnectAttempts: config.maxReconnectAttempts || 10,
      heartbeatInterval: config.heartbeatInterval || 30000,
      messageTimeout: config.messageTimeout || 5000,
    };
  }

  // ============= CONNECTION MANAGEMENT =============

  public async connectToChannels(channels: string[]): Promise<void> {
    console.log('[WS] 🚀 Initializing bulletproof WebSocket connections...');
    
    for (const channel of channels) {
      await this.connectToChannel(channel);
    }
    
    console.log('[WS] ✅ All channels connected successfully');
  }

  private async connectToChannel(channel: string): Promise<void> {
    // Don't reconnect if already connected
    const existingWs = this.connections.get(channel);
    if (existingWs && existingWs.readyState === WebSocket.OPEN) {
      console.log(`[WS] ⏭️ Channel ${channel} already connected`);
      return;
    }

    const wsUrl = `${this.config.url}/ws/${channel}`;
    
    return new Promise((resolve, reject) => {
      console.log(`[WS] 🔌 Connecting to channel: ${channel}`);
      
      const ws = new WebSocket(wsUrl);
      
      const state: ConnectionState = {
        channel,
        status: 'connecting',
        reconnectAttempts: 0,
        lastPing: Date.now(),
        lastPong: Date.now(),
        latency: 0,
      };
      
      this.connectionStates.set(channel, state);
      
      // Connection timeout
      const connectTimeout = setTimeout(() => {
        if (ws.readyState !== WebSocket.OPEN) {
          console.warn(`[WS] ⏱️ Connection timeout for ${channel}`);
          ws.close();
          this.handleConnectionFailure(channel);
          reject(new Error(`Connection timeout: ${channel}`));
        }
      }, 5000);
      
      ws.onopen = () => {
        clearTimeout(connectTimeout);
        console.log(`[WS] ✅ Channel connected: ${channel}`);
        state.status = 'connected';
        state.reconnectAttempts = 0;
        this.connections.set(channel, ws);
        this.startHeartbeat(channel, ws);
        this.processQueuedMessages(channel);
        this.emitEvent('connected', { channel });
        resolve();
      };
      
      ws.onmessage = (event) => {
        this.handleMessage(channel, event);
      };
      
      ws.onerror = (error) => {
        clearTimeout(connectTimeout);
        console.error(`[WS] ❌ Channel error ${channel}:`, error);
        state.status = 'error';
      };
      
      ws.onclose = (event) => {
        clearTimeout(connectTimeout);
        console.log(`[WS] 🔌 Channel closed: ${channel} (code: ${event.code})`);
        state.status = 'disconnected';
        this.handleConnectionClose(channel);
      };
    });
  }

  // ============= HEARTBEAT & HEALTH MONITORING =============

  private startHeartbeat(channel: string, ws: WebSocket): void {
    // Clear any existing heartbeat
    this.stopHeartbeat(channel);
    
    const heartbeat = setInterval(() => {
      const state = this.connectionStates.get(channel);
      if (!state) return;
      
      // Check if connection is still alive
      const timeSinceLastPong = Date.now() - state.lastPong;
      
      if (timeSinceLastPong > this.config.heartbeatInterval * 2) {
        console.warn(`[WS] 💔 No pong received from ${channel}, reconnecting...`);
        this.handleConnectionFailure(channel);
        return;
      }
      
      // Send ping
      if (ws.readyState === WebSocket.OPEN) {
        const pingTime = Date.now();
        state.lastPing = pingTime;
        
        try {
          ws.send(JSON.stringify({
            type: 'ping',
            timestamp: pingTime,
          }));
          console.log(`[WS] 💓 Heartbeat sent to ${channel}`);
        } catch (error) {
          console.error(`[WS] Failed to send heartbeat to ${channel}:`, error);
          this.handleConnectionFailure(channel);
        }
      } else {
        console.warn(`[WS] Connection not open for ${channel}, reconnecting...`);
        this.handleConnectionFailure(channel);
      }
    }, this.config.heartbeatInterval);
    
    this.heartbeatTimers.set(channel, heartbeat);
  }

  private stopHeartbeat(channel: string): void {
    const timer = this.heartbeatTimers.get(channel);
    if (timer) {
      clearInterval(timer);
      this.heartbeatTimers.delete(channel);
    }
  }

  // ============= MESSAGE HANDLING =============

  private handleMessage(channel: string, event: MessageEvent): void {
    const state = this.connectionStates.get(channel);
    if (state) {
      this.metrics.messagesReceived++;
    }
    
    try {
      const data = JSON.parse(event.data);
      
      // Handle pong response
      if (data.type === 'pong') {
        this.handlePong(channel, data);
        return;
      }
      
      // Emit to subscribers
      this.emitToSubscribers(channel, data);
      
      // Also emit specific event types
      if (data.type) {
        this.emitToSubscribers(`${channel}:${data.type}`, data.data || data);
      }
      
    } catch (error) {
      console.error(`[WS] Message parsing error on ${channel}:`, error);
    }
  }

  private handlePong(channel: string, data: any): void {
    const state = this.connectionStates.get(channel);
    if (state) {
      const now = Date.now();
      state.lastPong = now;
      state.latency = now - (data.timestamp || state.lastPing);
      console.log(`[WS] 💚 Pong received from ${channel} (latency: ${state.latency}ms)`);
    }
  }

  // ============= RECONNECTION LOGIC =============

  private handleConnectionClose(channel: string): void {
    this.stopHeartbeat(channel);
    this.connections.delete(channel);
    
    const state = this.connectionStates.get(channel);
    if (state && state.reconnectAttempts < this.config.maxReconnectAttempts) {
      this.scheduleReconnect(channel);
    } else {
      console.error(`[WS] 🛑 Max reconnect attempts reached for ${channel}`);
      this.emitEvent('max_reconnect_failed', { channel });
    }
  }

  private handleConnectionFailure(channel: string): void {
    const ws = this.connections.get(channel);
    if (ws) {
      ws.close();
    }
    this.stopHeartbeat(channel);
    this.handleConnectionClose(channel);
  }

  private scheduleReconnect(channel: string): void {
    const state = this.connectionStates.get(channel);
    if (!state) return;
    
    state.reconnectAttempts++;
    this.metrics.reconnections++;
    
    const delay = Math.min(
      this.config.reconnectInterval * Math.pow(2, state.reconnectAttempts - 1),
      30000 // Max 30 seconds
    );
    
    console.log(
      `[WS] 🔄 Reconnecting ${channel} in ${delay}ms (attempt ${state.reconnectAttempts}/${this.config.maxReconnectAttempts})`
    );
    
    setTimeout(() => {
      this.connectToChannel(channel).catch((error) => {
        console.error(`[WS] Reconnection failed for ${channel}:`, error);
      });
    }, delay);
  }

  // ============= MESSAGE QUEUING =============

  public send(channel: string, data: any): void {
    const ws = this.connections.get(channel);
    const state = this.connectionStates.get(channel);
    
    if (ws && ws.readyState === WebSocket.OPEN && state?.status === 'connected') {
      try {
        const message = JSON.stringify(data);
        ws.send(message);
        this.metrics.messagesSent++;
        console.log(`[WS] 📤 Message sent to ${channel}`);
      } catch (error) {
        console.error(`[WS] Failed to send message to ${channel}:`, error);
        this.queueMessage(channel, data);
      }
    } else {
      console.warn(`[WS] Channel ${channel} not ready, queuing message`);
      this.queueMessage(channel, data);
    }
  }

  private queueMessage(channel: string, data: any): void {
    const queue = this.messageQueues.get(channel) || [];
    
    const queuedMessage: QueuedMessage = {
      id: `msg_${++this.messageIdCounter}`,
      channel,
      data,
      timestamp: Date.now(),
      attempts: 0,
    };
    
    queue.push(queuedMessage);
    this.messageQueues.set(channel, queue);
    
    console.log(`[WS] 📥 Message queued for ${channel} (queue size: ${queue.length})`);
  }

  private processQueuedMessages(channel: string): void {
    const queue = this.messageQueues.get(channel);
    if (!queue || queue.length === 0) return;
    
    console.log(`[WS] 📤 Processing ${queue.length} queued messages for ${channel}`);
    
    const ws = this.connections.get(channel);
    if (!ws || ws.readyState !== WebSocket.OPEN) return;
    
    const processedMessages: string[] = [];
    
    for (const msg of queue) {
      try {
        ws.send(JSON.stringify(msg.data));
        processedMessages.push(msg.id);
        this.metrics.messagesSent++;
      } catch (error) {
        console.error(`[WS] Failed to process queued message:`, error);
        msg.attempts++;
        
        if (msg.attempts >= 3) {
          processedMessages.push(msg.id);
          console.warn(`[WS] Message ${msg.id} failed after 3 attempts, dropping`);
        }
      }
    }
    
    // Remove processed messages
    const remainingQueue = queue.filter(msg => !processedMessages.includes(msg.id));
    this.messageQueues.set(channel, remainingQueue);
    
    console.log(`[WS] ✅ Processed ${processedMessages.length} queued messages`);
  }

  // ============= SUBSCRIPTION MANAGEMENT =============

  public subscribe(event: string, callback: (data: any) => void): () => void {
    if (!this.subscribers.has(event)) {
      this.subscribers.set(event, new Set());
    }
    this.subscribers.get(event)!.add(callback);
    
    // Return unsubscribe function
    return () => {
      this.subscribers.get(event)?.delete(callback);
    };
  }

  private emitToSubscribers(event: string, data: any): void {
    this.subscribers.get(event)?.forEach(callback => {
      try {
        callback(data);
      } catch (error) {
        console.error(`[WS] Error in subscriber for ${event}:`, error);
      }
    });
  }

  private emitEvent(event: string, data: any): void {
    this.emitToSubscribers(event, data);
    this.emitToSubscribers('*', { event, data });
  }

  // ============= CLEANUP =============

  public disconnect(): void {
    console.log('[WS] 🛑 Disconnecting all WebSocket connections...');
    
    // Stop all heartbeats
    this.heartbeatTimers.forEach((timer) => clearInterval(timer));
    this.heartbeatTimers.clear();
    
    // Close all connections
    this.connections.forEach((ws, channel) => {
      console.log(`[WS] Closing connection: ${channel}`);
      ws.close();
    });
    
    this.connections.clear();
    this.connectionStates.clear();
    this.messageQueues.clear();
    
    console.log('[WS] ✅ All connections closed');
  }

  // ============= METRICS & MONITORING =============

  public getMetrics() {
    return {
      ...this.metrics,
      connections: this.connections.size,
      queuedMessages: Array.from(this.messageQueues.values()).reduce(
        (sum, queue) => sum + queue.length,
        0
      ),
      uptime: Date.now() - this.metrics.uptime,
      connectionStates: Array.from(this.connectionStates.entries()).map(([channel, state]) => ({
        channel,
        status: state.status,
        reconnectAttempts: state.reconnectAttempts,
        latency: state.latency,
      })),
    };
  }

  public getConnectionState(channel: string): ConnectionState | undefined {
    return this.connectionStates.get(channel);
  }
}

// Export singleton instance
export default new BulletproofWebSocketManager();

