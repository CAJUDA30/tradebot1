import { useEffect, useState, useRef } from 'react';
import ApiService from '../services/api.service';

interface PerformanceData {
  cpu: number;
  memory: number;
  latency: {
    websocket: number;
    api: number;
    execution: number;
    ai: number;
  };
  throughput: {
    messagesPerSecond: number;
    tradesPerMinute: number;
    dataProcessed: number;
  };
  errors: {
    rate: number;
    recent: Array<{
      timestamp: Date;
      component: string;
      message: string;
      severity: string;
    }>;
  };
}

export const usePerformanceStream = () => {
  const [performance, setPerformance] = useState<PerformanceData | null>(null);
  const [history, setHistory] = useState<PerformanceData[]>([]);
  const [isConnected, setIsConnected] = useState(false);
  const wsRef = useRef<WebSocket | null>(null);

  useEffect(() => {
    // Connect to performance WebSocket
    const wsUrl = process.env.NEXT_PUBLIC_WS_URL || 'ws://localhost:8080';
    wsRef.current = new WebSocket(`${wsUrl}/ws/performance`);
    
    wsRef.current.onopen = () => {
      console.log('📊 Performance WebSocket connected');
      setIsConnected(true);
    };
    
    wsRef.current.onmessage = (event) => {
      try {
        const data = JSON.parse(event.data);
        
        if (data.channel === 'performance' && data.data) {
          setPerformance(data.data);
          setHistory(prev => [...prev.slice(-59), data.data]); // Keep last 60 points
        }
      } catch (error) {
        console.error('Failed to parse performance data:', error);
      }
    };
    
    wsRef.current.onerror = (error) => {
      console.error('Performance WebSocket error:', error);
      setIsConnected(false);
    };

    wsRef.current.onclose = () => {
      console.log('📊 Performance WebSocket disconnected');
      setIsConnected(false);
    };
    
    // Subscribe to performance updates via main API
    const unsubscribe = ApiService.subscribe('performance', (data: PerformanceData) => {
      setPerformance(data);
      setHistory(prev => [...prev.slice(-59), data]);
    });
    
    return () => {
      wsRef.current?.close();
      unsubscribe();
    };
  }, []);
  
  return {
    current: performance,
    history,
    isConnected,
  };
};

// Hook for real-time stats
export const useStatsStream = () => {
  const [stats, setStats] = useState<any>(null);

  useEffect(() => {
    const unsubscribe = ApiService.subscribe('stats', (data: any) => {
      setStats(data);
    });

    // Fetch initial data
    ApiService.getStats().then(setStats).catch(console.error);

    return unsubscribe;
  }, []);

  return stats;
};

// Hook for real-time positions
export const usePositionsStream = () => {
  const [positions, setPositions] = useState<any[]>([]);

  useEffect(() => {
    const unsubscribe = ApiService.subscribe('positions', (data: any) => {
      setPositions(data);
    });

    // Fetch initial data
    ApiService.getPositions().then(setPositions).catch(console.error);

    return unsubscribe;
  }, []);

  return positions;
};

// Hook for real-time consensus
export const useConsensusStream = () => {
  const [consensus, setConsensus] = useState<any>(null);

  useEffect(() => {
    const unsubscribe = ApiService.subscribe('consensus', (data: any) => {
      setConsensus(data);
    });

    // Fetch initial data
    ApiService.getCurrentConsensus().then(setConsensus).catch(console.error);

    return unsubscribe;
  }, []);

  return consensus;
};

// Hook for real-time trades
export const useTradesStream = () => {
  const [trades, setTrades] = useState<any[]>([]);

  useEffect(() => {
    const unsubscribe = ApiService.subscribe('trade', (trade: any) => {
      setTrades(prev => [trade, ...prev.slice(0, 49)]); // Keep last 50 trades
    });

    return unsubscribe;
  }, []);

  return trades;
};

// Hook for sentiment updates
export const useSentimentStream = (symbol?: string) => {
  const [sentiment, setSentiment] = useState<any>(null);
  const wsRef = useRef<WebSocket | null>(null);

  useEffect(() => {
    const wsUrl = process.env.NEXT_PUBLIC_WS_URL || 'ws://localhost:8080';
    wsRef.current = new WebSocket(`${wsUrl}/ws/sentiment`);
    
    wsRef.current.onmessage = (event) => {
      try {
        const data = JSON.parse(event.data);
        
        if (data.type === 'sentiment_update' || data.type === 'sentiment_response') {
          if (!symbol || data.symbol === symbol) {
            setSentiment(data.data);
          }
        }
      } catch (error) {
        console.error('Failed to parse sentiment data:', error);
      }
    };

    wsRef.current.onopen = () => {
      if (symbol) {
        // Request sentiment for specific symbol
        wsRef.current?.send(JSON.stringify({ symbol }));
      }
    };
    
    return () => {
      wsRef.current?.close();
    };
  }, [symbol]);

  return sentiment;
};

