// Offline queue for PWA - stores actions when offline and syncs when online

interface QueuedAction {
  id: string;
  type: 'harvest' | 'sale';
  data: any;
  timestamp: number;
  retries: number;
}

const QUEUE_KEY = 'agaciro_offline_queue';
const MAX_RETRIES = 3;

export const offlineQueue = {
  // Add action to queue
  add: (type: 'harvest' | 'sale', data: any): string => {
    if (typeof window === 'undefined') return '';
    
    const queue = offlineQueue.getAll();
    const id = `${Date.now()}-${Math.random().toString(36).substr(2, 9)}`;
    
    queue.push({
      id,
      type,
      data,
      timestamp: Date.now(),
      retries: 0,
    });
    
    localStorage.setItem(QUEUE_KEY, JSON.stringify(queue));
    return id;
  },

  // Get all queued actions
  getAll: (): QueuedAction[] => {
    if (typeof window === 'undefined') return [];
    
    try {
      const stored = localStorage.getItem(QUEUE_KEY);
      return stored ? JSON.parse(stored) : [];
    } catch {
      return [];
    }
  },

  // Remove action from queue
  remove: (id: string): void => {
    if (typeof window === 'undefined') return;
    
    const queue = offlineQueue.getAll();
    const filtered = queue.filter((action) => action.id !== id);
    localStorage.setItem(QUEUE_KEY, JSON.stringify(filtered));
  },

  // Clear all queued actions
  clear: (): void => {
    if (typeof window !== 'undefined') {
      localStorage.removeItem(QUEUE_KEY);
    }
  },

  // Process queue when online
  processQueue: async (): Promise<void> => {
    if (typeof window === 'undefined' || !navigator.onLine) return;
    
    const queue = offlineQueue.getAll();
    if (queue.length === 0) return;

    // Dynamic import to avoid circular dependencies
    const { harvestsApi, salesApi } = await import('./api');
    
    for (const action of queue) {
      try {
        if (action.type === 'harvest') {
          await harvestsApi.create(action.data);
        } else if (action.type === 'sale') {
          await salesApi.create(action.data);
        }
        
        offlineQueue.remove(action.id);
      } catch (error) {
        // Increment retries
        action.retries += 1;
        if (action.retries >= MAX_RETRIES) {
          offlineQueue.remove(action.id);
          console.error(`Failed to sync ${action.type} after ${MAX_RETRIES} retries:`, error);
        } else {
          // Update queue with incremented retries
          const queue = offlineQueue.getAll();
          const updated = queue.map((a) => 
            a.id === action.id ? { ...a, retries: action.retries } : a
          );
          localStorage.setItem(QUEUE_KEY, JSON.stringify(updated));
        }
      }
    }
  },

  // Check if we're online and process queue
  init: (): void => {
    if (typeof window === 'undefined') return;
    
    // Process queue when coming online
    window.addEventListener('online', () => {
      offlineQueue.processQueue();
    });

    // Process queue on load if online
    if (navigator.onLine) {
      offlineQueue.processQueue();
    }
  },
};

// Initialize on module load
if (typeof window !== 'undefined') {
  offlineQueue.init();
}

