import axios from 'axios';
import * as authLib from './auth';

const API_URL = process.env.NEXT_PUBLIC_API_URL || 'http://localhost:3001';

const api = axios.create({
  baseURL: `${API_URL}/api`,
  headers: {
    'Content-Type': 'application/json',
  },
});

// Add token to requests if available
api.interceptors.request.use((config) => {
  if (typeof window !== 'undefined') {
    const token = authLib.auth.getToken();
    if (token) {
      config.headers.Authorization = `Bearer ${token}`;
    }
  }
  return config;
});

// Handle 401 errors (unauthorized) - redirect to login
api.interceptors.response.use(
  (response) => response,
  (error) => {
    if (error.response?.status === 401) {
      authLib.auth.logout();
      if (typeof window !== 'undefined') {
        window.location.href = '/login';
      }
    }
    return Promise.reject(error);
  }
);

export default api;

// Auth endpoints
export const authApi = {
  login: (email: string, password: string) =>
    api.post('/auth/login', { email, password }),
  register: (data: any) =>
    api.post('/auth/register', data),
  me: () =>
    api.get('/auth/me'),
  refresh: () =>
    api.post('/auth/refresh'),
};

// Coops endpoints
export const coopsApi = {
  list: () => api.get('/coops'),
  get: (id: string) => api.get(`/coops/${id}`),
  create: (data: any) => api.post('/coops', data),
  update: (id: string, data: any) => api.put(`/coops/${id}`, data),
  getMembers: (id: string) => api.get(`/coops/${id}/members`),
};

// Farmers endpoints
export const farmersApi = {
  list: (params?: any) => api.get('/farmers', { params }),
  get: (id: string) => api.get(`/farmers/${id}`),
  create: (data: any) => api.post('/farmers', data),
  update: (id: string, data: any) => api.put(`/farmers/${id}`, data),
};

// Crops endpoints
export const cropsApi = {
  list: () => api.get('/crops'),
  create: (data: any) => api.post('/crops', data),
};

// Harvests endpoints
export const harvestsApi = {
  list: (params?: any) => api.get('/harvests', { params }),
  create: (data: any) => api.post('/harvests', data),
  getStats: () => api.get('/harvests/stats'),
};

// Sales endpoints
export const salesApi = {
  list: (params?: any) => api.get('/sales', { params }),
  create: (data: any) => api.post('/sales', data),
  getStats: () => api.get('/sales/stats'),
};

// Marketplace endpoints (public)
export const marketplaceApi = {
  browse: () => api.get('/marketplace'),
  getCoopListings: (coopId: string) => api.get(`/marketplace/coops/${coopId}/listings`),
};

// Analytics endpoints
export const analyticsApi = {
  getSummary: () => api.get('/analytics/summary'),
  getEarnings: () => api.get('/analytics/earnings'),
};

// Purchase requests endpoints
export const purchaseRequestsApi = {
  list: (params?: any) => api.get('/purchase-requests', { params }),
  create: (data: any) => api.post('/purchase-requests', data),
  update: (id: string, data: any) => api.put(`/purchase-requests/${id}`, data),
};

// Deliveries endpoints
export const deliveriesApi = {
  list: (params?: any) => api.get('/deliveries', { params }),
  create: (data: any) => api.post('/deliveries', data),
  update: (id: string, data: any) => api.put(`/deliveries/${id}`, data),
};

