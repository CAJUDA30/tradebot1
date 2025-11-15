import axios, { AxiosInstance } from 'axios';

class ApiService {
  private api: AxiosInstance;
  private socket: WebSocket | null = null;
  private subscribers: Map<string, Set<Function>> = new Map();
  private reconnectAttempts = 0;
  private maxReconnectAttempts = 5;
  private reconnectDelay = 1000;

  constructor() {
    // Setup REST API client
    this.api = axios.create({
      baseURL: process.env.NEXT_PUBLIC_API_URL || 'http://localhost:8080',
      timeout: 10000,
      headers: {
        'Content-Type': 'application/json',
      },
    });

    // Setup request/response interceptors
    this.api.interceptors.request.use(
      (config) => {
        const token = localStorage.getItem('auth_token');
        if (token) {
          config.headers.Authorization = `Bearer ${token}`;
        }
        return config;
      },
      (error) => Promise.reject(error)
    );

    this.api.interceptors.response.use(
      (response) => response,
      async (error) => {
        if (error.response?.status === 401) {
          // Handle authentication
          console.warn('Unauthorized request');
        }
        return Promise.reject(error);
      }
    );
  }

  // WebSocket Connection Management
  async connectWebSocket(): Promise<void> {
    const wsUrl = process.env.NEXT_PUBLIC_WS_URL || 'ws://localhost:8080';
    
    try {
      this.socket = new WebSocket(`${wsUrl}/ws/live`);

      this.socket.onopen = () => {
        console.log('✅ WebSocket connected');
        this.reconnectAttempts = 0;
        this.emit('connection', { status: 'connected' });
        
        // Subscribe to default channels
        this.subscribeToChannels(['stats', 'positions', 'consensus', 'trades']);
      };

      this.socket.onclose = () => {
        console.log('🔌 WebSocket disconnected');
        this.emit('connection', { status: 'disconnected' });
        
        // Attempt to reconnect
        if (this.reconnectAttempts < this.maxReconnectAttempts) {
          this.reconnectAttempts++;
          setTimeout(() => {
            console.log(`🔄 Reconnecting... Attempt ${this.reconnectAttempts}`);
            this.connectWebSocket();
          }, this.reconnectDelay * this.reconnectAttempts);
        }
      };

      this.socket.onerror = (error) => {
        console.error('❌ WebSocket error:', error);
        this.emit('connection', { status: 'error', error });
      };

      // Handle incoming messages
      this.socket.onmessage = (event) => {
        try {
          const message = JSON.parse(event.data);
          this.handleWebSocketMessage(message);
        } catch (error) {
          console.error('Failed to parse WebSocket message:', error);
        }
      };
    } catch (error) {
      console.error('Failed to connect WebSocket:', error);
    }
  }

  disconnect(): void {
    if (this.socket) {
      this.socket.close();
      this.socket = null;
    }
  }

  private handleWebSocketMessage(message: any) {
    const { channel, type, data, timestamp } = message;
    
    if (type) {
      // Emit by message type
      this.emit(type, data);
    }
    
    if (channel) {
      // Emit by channel
      this.emit(channel, data);
    }
    
    // Update local cache
    if (channel) {
      this.updateCache(channel, data);
    }
  }

  private subscribeToChannels(channels: string[]) {
    if (!this.socket || this.socket.readyState !== WebSocket.OPEN) {
      console.warn('WebSocket not connected, cannot subscribe');
      return;
    }

    channels.forEach(channel => {
      this.socket?.send(JSON.stringify({
        type: 'subscribe',
        channel,
      }));
    });
  }

  // Data subscription management
  subscribe(channel: string, callback: Function): () => void {
    if (!this.subscribers.has(channel)) {
      this.subscribers.set(channel, new Set());
    }
    
    this.subscribers.get(channel)?.add(callback);
    
    // Return unsubscribe function
    return () => {
      this.subscribers.get(channel)?.delete(callback);
      if (this.subscribers.get(channel)?.size === 0) {
        this.subscribers.delete(channel);
      }
    };
  }

  private emit(channel: string, data: any) {
    this.subscribers.get(channel)?.forEach(callback => {
      try {
        callback(data);
      } catch (error) {
        console.error(`Error in subscriber callback for ${channel}:`, error);
      }
    });
  }

  // Trading Dashboard API
  async getStats() {
    const { data } = await this.api.get('/api/stats');
    return data;
  }

  async getPositions() {
    const { data } = await this.api.get('/api/positions');
    return data;
  }

  async getPosition(id: string) {
    const { data } = await this.api.get(`/api/positions/${id}`);
    return data;
  }

  async closePosition(id: string, params?: any) {
    const { data } = await this.api.post(`/api/positions/${id}/close`, params);
    return data;
  }

  async updatePosition(id: string, updates: any) {
    const { data } = await this.api.put(`/api/positions/${id}/update`, updates);
    return data;
  }

  // Trading Control API
  async startTrading() {
    const { data } = await this.api.post('/api/trading/start');
    this.emit('trading-status', { isTrading: true });
    return data;
  }

  async stopTrading() {
    const { data } = await this.api.post('/api/trading/stop');
    this.emit('trading-status', { isTrading: false });
    return data;
  }

  async getTradingStatus() {
    const { data } = await this.api.get('/api/trading/status');
    return data;
  }

  async getTradingConfig() {
    const { data } = await this.api.get('/api/trading/config');
    return data;
  }

  async updateTradingConfig(config: any) {
    const { data } = await this.api.put('/api/trading/config', config);
    return data;
  }

  // 8-Layer Consensus API
  async getCurrentConsensus() {
    const { data } = await this.api.get('/api/consensus/current');
    return data;
  }

  async getConsensusHistory(params?: { limit?: number; offset?: number }) {
    const { data } = await this.api.get('/api/consensus/history', { params });
    return data;
  }

  async getLayerDetails(layer: number) {
    const { data } = await this.api.get(`/api/consensus/layer/${layer}`);
    return data;
  }

  async verifySymbol(symbol: string) {
    const { data } = await this.api.post(`/api/consensus/verify/${symbol}`);
    return data;
  }

  // Social Sentiment API
  async getSentiment(symbol: string) {
    const { data } = await this.api.get(`/api/sentiment/${symbol}`);
    return data;
  }

  async getTrendingSentiment() {
    const { data } = await this.api.get('/api/sentiment/trending');
    return data;
  }

  async getSentimentAlerts() {
    const { data } = await this.api.get('/api/sentiment/alerts');
    return data;
  }

  // Performance API
  async getPerformanceMetrics() {
    const { data } = await this.api.get('/api/performance/metrics');
    return data;
  }

  async getProfitData(timeframe: string = '1D') {
    const { data } = await this.api.get('/api/performance/profit', {
      params: { timeframe }
    });
    return data;
  }

  async getTradeHistory(params?: { limit?: number; offset?: number }) {
    const { data } = await this.api.get('/api/performance/trades', { params });
    return data;
  }

  async getHourlyPerformance() {
    const { data } = await this.api.get('/api/performance/hourly');
    return data;
  }

  // Settings API
  async getSettings() {
    const { data } = await this.api.get('/api/settings');
    return data;
  }

  async updateSettings(settings: any) {
    const { data } = await this.api.put('/api/settings', settings);
    this.emit('settings-updated', settings);
    return data;
  }

  async exportSettings() {
    const { data } = await this.api.get('/api/settings/export');
    return data;
  }

  async importSettings(settings: any) {
    const { data } = await this.api.post('/api/settings/import', settings);
    return data;
  }

  // Verification & Debug API
  async getVerificationLogs(params?: { limit?: number; symbol?: string }) {
    const { data } = await this.api.get('/api/verification/logs', { params });
    return data;
  }

  async getDebugLogs(params?: { level?: string; component?: string }) {
    const { data } = await this.api.get('/api/debug/logs', { params });
    return data;
  }

  async getIssues() {
    const { data } = await this.api.get('/api/issues');
    return data;
  }

  async autoFixIssue(id: string) {
    const { data } = await this.api.post(`/api/issues/${id}/fix`);
    return data;
  }

  // Health check
  async healthCheck() {
    const { data } = await this.api.get('/api/health');
    return data;
  }

  // Cache Management
  private cache: Map<string, { data: any; timestamp: number }> = new Map();
  private cacheTimeout = 5000; // 5 seconds

  private updateCache(key: string, data: any) {
    this.cache.set(key, {
      data,
      timestamp: Date.now(),
    });
  }

  private getFromCache(key: string): any | null {
    const cached = this.cache.get(key);
    if (cached && Date.now() - cached.timestamp < this.cacheTimeout) {
      return cached.data;
    }
    return null;
  }

  async getCachedOrFetch(key: string, fetcher: () => Promise<any>): Promise<any> {
    const cached = this.getFromCache(key);
    if (cached) return cached;
    
    const data = await fetcher();
    this.updateCache(key, data);
    return data;
  }
}

export default new ApiService();

