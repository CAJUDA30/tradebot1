// Complete API Service with Fixed WebSocket Integration
import axios, { AxiosInstance } from 'axios';
import wsManager from './FixedWebSocketManager';

// ============= TYPES =============

export interface StatsResponse {
  daily_pnl: number;
  daily_pnl_change: number;
  win_rate: number;
  win_rate_change: number;
  trades_won: number;
  total_trades: number;
  active_positions: number;
  max_positions: number;
  system_health: number;
  latency: number;
  is_trading: boolean;
  daily_target: number;
}

export interface PositionResponse {
  id: string;
  symbol: string;
  side: 'SHORT' | 'LONG';
  entry_price: number;
  current_price: number;
  size: number;
  leverage: number;
  pnl: number;
  pnl_percent: number;
  duration: string;
  stop_loss: number;
  take_profit: number;
  consensus: number;
  status: string;
}

export interface ConsensusLayer {
  name: string;
  layer_number: number;
  confidence: number;
  status: string;
  metrics: any;
  duration: number;
}

export interface ConsensusResponse {
  layers: ConsensusLayer[];
  overall_consensus: number;
  decision: string;
  quality_score: number;
  timestamp: string;
}

export interface SentimentResponse {
  symbol: string;
  composite_score: number;
  grok_analysis: {
    trading_recommendation: string;
    confidence: number;
    key_insights: string[];
    manipulation_detected: boolean;
  };
  twitter_metrics: {
    sentiment_score: number;
    velocity: number;
    influencer_sentiment: number;
    total_mentions: number;
  };
  telegram_metrics: {
    sentiment_score: number;
    activity_rate: number;
    group_count: number;
  };
  timestamp: string;
}

export interface TradeResponse {
  success: boolean;
  message: string;
  trade_id?: string;
  consensus_score: number;
  reason?: string;
}

// ============= NEW WALLET TYPES =============

export interface WalletBalanceResponse {
  address: string;
  total_balance: number;
  available_balance: number;
  in_orders: number;
  assets: AssetBalance[];
  total_value_usdt: number;
}

export interface AssetBalance {
  symbol: string;
  free: number;
  locked: number;
  value_usdt: number;
}

export interface WalletTransaction {
  id: string;
  timestamp: string;
  transaction_type: string;
  symbol: string;
  amount: number;
  balance_after: number;
  status: string;
}

// ============= NEW SIGNALS TYPES =============

export interface TradingSignal {
  id: string;
  symbol: string;
  action: 'LONG' | 'SHORT';
  confidence: number;
  entry_price: number;
  target_price: number;
  stop_loss: number;
  risk_reward: number;
  consensus: number;
  reasoning: string[];
  timestamp: string;
  status: 'active' | 'executed' | 'expired';
}

// ============= NEW TRADE EXECUTION TYPES =============

export interface TradeExecutionRequest {
  symbol: string;
  side: 'LONG' | 'SHORT';
  amount: number;
  leverage: number;
  entry_price?: number;
  stop_loss?: number;
  take_profit?: number;
}

export interface TradeExecutionResponse {
  success: boolean;
  message: string;
  trade_id?: string;
  consensus_score: number;
  reason?: string;
}

// ============= VERIFICATION LOG TYPES =============

export interface VerificationLog {
  id: string;
  symbol: string;
  timestamp: string;
  status: 'APPROVED' | 'REJECTED';
  confidence: number;
  layers: LayerVerification[];
}

export interface LayerVerification {
  layer_number: number;
  name: string;
  confidence: number;
  status: 'PASSED' | 'FAILED';
  duration: number;
}

// ============= API SERVICE =============

class ApiService {
  private api: AxiosInstance;
  private wsManager: typeof wsManager;
  
  constructor() {
    // Initialize REST API client
    this.api = axios.create({
      baseURL: process.env.NEXT_PUBLIC_API_URL || 'http://localhost:8080',
      timeout: 10000,
      headers: {
        'Content-Type': 'application/json',
      },
    });

    // Setup response interceptor for error handling
    this.api.interceptors.response.use(
      response => response,
      error => {
        console.error('API Error:', error.message);
        throw error;
      }
    );

    // Use fixed WebSocket manager (prevents resource exhaustion)
    this.wsManager = wsManager;
  }

  // ============= WEBSOCKET MANAGEMENT =============
  
  async connectWebSockets() {
    // Check if already connected to avoid duplicate connections
    if (this.wsManager.isConnected()) {
      console.log('[ApiService] ⏭️ WebSocket channels already connected, skipping...');
      return;
    }
    
    console.log('[ApiService] 🚀 Connecting to ALL 7 WebSocket channels...');
    
    try {
      // ✅ Connect to ALL 7 channels for complete real-time updates
      await this.wsManager.connect([
        'live',          // Dashboard stats
        'trades',        // Position updates
        'consensus',     // 8-layer consensus updates
        'sentiment',     // Social sentiment updates (Layer 8)
        'performance',   // Performance metrics
        'verification',  // Verification logs
        'debug',         // Debug console
      ]);
      
      console.log('[ApiService] ✅ All 7 WebSocket channels connected successfully!');
    } catch (error) {
      console.error('[ApiService] ❌ WebSocket connection error:', error);
    }
  }

  // WebSocket connection is now handled by BulletproofWebSocketManager

  // Subscribe to WebSocket events (delegates to bulletproof manager)
  subscribe(event: string, callback: (data: any) => void): () => void {
    return this.wsManager.subscribe(event, callback);
  }

  disconnectWebSockets() {
    console.log('[ApiService] 🛑 Disconnecting all WebSockets...');
    this.wsManager.disconnect();
  }

  // Get WebSocket metrics
  getWebSocketMetrics() {
    return this.wsManager.getMetrics();
  }

  // ============= DASHBOARD APIS =============
  
  async getStats(): Promise<StatsResponse> {
    const { data } = await this.api.get<StatsResponse>('/api/stats');
    return data;
  }

  async getPositions(): Promise<PositionResponse[]> {
    const { data } = await this.api.get<PositionResponse[]>('/api/positions');
    return data;
  }

  async getPosition(id: string): Promise<PositionResponse> {
    const { data } = await this.api.get<PositionResponse>(`/api/positions/${id}`);
    return data;
  }

  async closePosition(id: string): Promise<any> {
    const { data } = await this.api.post(`/api/positions/${id}/close`);
    return data;
  }

  async updatePosition(id: string, updates: any): Promise<any> {
    const { data } = await this.api.put(`/api/positions/${id}/update`, updates);
    return data;
  }

  // ============= TRADING CONTROL APIS =============
  
  async startTrading(): Promise<{ success: boolean; message: string }> {
    const { data } = await this.api.post('/api/trading/start');
    this.emit('trading:started', data);
    return data;
  }

  async stopTrading(): Promise<{ success: boolean; message: string }> {
    const { data } = await this.api.post('/api/trading/stop');
    this.emit('trading:stopped', data);
    return data;
  }

  async getTradingStatus(): Promise<any> {
    const { data } = await this.api.get('/api/trading/status');
    return data;
  }

  async getTradingConfig(): Promise<any> {
    const { data } = await this.api.get('/api/trading/config');
    return data;
  }

  async updateTradingConfig(config: any): Promise<any> {
    const { data } = await this.api.put('/api/trading/config', config);
    return data;
  }

  // ============= 8-LAYER CONSENSUS APIS =============
  
  async getCurrentConsensus(): Promise<ConsensusResponse> {
    const { data } = await this.api.get<ConsensusResponse>('/api/consensus/current');
    return data;
  }

  async getConsensusHistory(params?: { limit?: number; offset?: number }): Promise<any> {
    const { data } = await this.api.get('/api/consensus/history', { params });
    return data;
  }

  async getLayerDetails(layer: number): Promise<any> {
    const { data } = await this.api.get(`/api/consensus/layer/${layer}`);
    return data;
  }

  async verifySymbol(symbol: string): Promise<any> {
    const { data } = await this.api.post(`/api/consensus/verify/${symbol}`);
    return data;
  }

  // ============= SOCIAL SENTIMENT APIS (LAYER 8) =============
  
  async getSentiment(symbol: string): Promise<SentimentResponse> {
    const { data } = await this.api.get<SentimentResponse>(`/api/sentiment/${symbol}`);
    return data;
  }

  async getTrendingSentiment(): Promise<any> {
    const { data } = await this.api.get('/api/sentiment/trending');
    return data;
  }

  async getSentimentAlerts(): Promise<any> {
    const { data } = await this.api.get('/api/sentiment/alerts');
    return data;
  }

  // ============= PERFORMANCE APIS =============
  
  async getPerformanceMetrics(): Promise<any> {
    const { data } = await this.api.get('/api/performance/metrics');
    return data;
  }

  async getProfitData(timeframe: string = '1D'): Promise<any> {
    const { data } = await this.api.get('/api/performance/profit', {
      params: { timeframe }
    });
    return data;
  }

  async getTradeHistory(params?: { limit?: number; offset?: number }): Promise<any> {
    const { data } = await this.api.get('/api/performance/trades', { params });
    return data;
  }

  async getHourlyPerformance(): Promise<any> {
    const { data } = await this.api.get('/api/performance/hourly');
    return data;
  }

  // ============= SETTINGS APIS =============
  
  async getSettings(): Promise<any> {
    const { data } = await this.api.get('/api/settings');
    return data;
  }

  async updateSettings(settings: any): Promise<any> {
    const { data } = await this.api.put('/api/settings', settings);
    return data;
  }

  // ============= HEALTH CHECK =============
  
  async healthCheck(): Promise<any> {
    const { data } = await this.api.get('/api/health');
    return data;
  }

  // ============= NEW: WALLET APIS =============
  
  async getWalletBalance(): Promise<WalletBalanceResponse> {
    const { data } = await this.api.get<WalletBalanceResponse>('/api/wallet/balance');
    return data;
  }

  async getWalletHistory(limit: number = 50): Promise<WalletTransaction[]> {
    const { data } = await this.api.get<WalletTransaction[]>('/api/wallet/history', {
      params: { limit }
    });
    return data;
  }

  // ============= NEW: SIGNALS APIS =============
  
  async getSignals(): Promise<TradingSignal[]> {
    const { data} = await this.api.get<TradingSignal[]>('/api/signals');
    return data;
  }

  async getSignal(id: string): Promise<TradingSignal> {
    const { data } = await this.api.get<TradingSignal>(`/api/signals/${id}`);
    return data;
  }

  async executeSignal(id: string): Promise<TradeExecutionResponse> {
    const { data } = await this.api.post<TradeExecutionResponse>(`/api/signals/${id}/execute`);
    return data;
  }

  // ============= NEW: TRADE EXECUTION API =============
  
  async executeTrade(params: TradeExecutionRequest): Promise<TradeExecutionResponse> {
    const { data } = await this.api.post<TradeExecutionResponse>('/api/trading/execute', params);
    return data;
  }

  // ============= NEW: VERIFICATION LOGS API =============
  
  async getVerificationLogs(params?: { limit?: number; offset?: number }): Promise<VerificationLog[]> {
    const { data } = await this.api.get<VerificationLog[]>('/api/verification/logs', { params });
    return data;
  }
}

// Export singleton instance
export default new ApiService();

