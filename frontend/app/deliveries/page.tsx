'use client';

import { useEffect, useState } from 'react';
import { useRouter } from 'next/navigation';
import { auth } from '@/lib/auth';
import { deliveriesApi, farmersApi } from '@/lib/api';
import Navbar from '@/components/layout/Navbar';

interface Delivery {
  id: string;
  purchase_request_id?: string;
  sale_id?: string;
  coop_id: string;
  buyer_id: string;
  delivery_location: string;
  delivery_date: string;
  status: string;
  assigned_to?: string;
  distance_km?: number;
  estimated_duration_minutes?: number;
  actual_delivery_time?: string;
  notes?: string;
  created_at: string;
}

interface Farmer {
  id: string;
  first_name: string;
  last_name: string;
}

export default function DeliveriesPage() {
  const router = useRouter();
  const [deliveries, setDeliveries] = useState<Delivery[]>([]);
  const [farmers, setFarmers] = useState<Farmer[]>([]);
  const [loading, setLoading] = useState(true);
  const [editingDelivery, setEditingDelivery] = useState<string | null>(null);
  const [editForm, setEditForm] = useState({
    status: '',
    assigned_to: '',
    distance_km: '',
    estimated_duration_minutes: '',
    notes: '',
  });

  useEffect(() => {
    if (!auth.isAuthenticated()) {
      router.push('/login');
      return;
    }

    loadData();
  }, [router]);

  const loadData = async () => {
    try {
      const [deliveriesRes, farmersRes] = await Promise.all([
        deliveriesApi.list(),
        farmersApi.list(),
      ]);
      setDeliveries(deliveriesRes.data);
      setFarmers(farmersRes.data);
    } catch (error) {
      console.error('Failed to load data:', error);
    } finally {
      setLoading(false);
    }
  };

  const handleUpdate = async (id: string) => {
    try {
      await deliveriesApi.update(id, {
        status: editForm.status || undefined,
        assigned_to: editForm.assigned_to || undefined,
        distance_km: editForm.distance_km ? parseFloat(editForm.distance_km) : undefined,
        estimated_duration_minutes: editForm.estimated_duration_minutes ? parseInt(editForm.estimated_duration_minutes) : undefined,
        notes: editForm.notes || undefined,
      });
      setEditingDelivery(null);
      setEditForm({
        status: '',
        assigned_to: '',
        distance_km: '',
        estimated_duration_minutes: '',
        notes: '',
      });
      loadData();
    } catch (error) {
      console.error('Failed to update delivery:', error);
      alert('Failed to update delivery. Please try again.');
    }
  };

  const startEditing = (delivery: Delivery) => {
    setEditingDelivery(delivery.id);
    setEditForm({
      status: delivery.status,
      assigned_to: delivery.assigned_to || '',
      distance_km: delivery.distance_km?.toString() || '',
      estimated_duration_minutes: delivery.estimated_duration_minutes?.toString() || '',
      notes: delivery.notes || '',
    });
  };

  if (loading) {
    return (
      <div className="min-h-screen bg-gray-50">
        <Navbar />
        <div className="container mx-auto px-4 py-8">
          <p className="text-gray-600">Loading deliveries...</p>
        </div>
      </div>
    );
  }

  const user = auth.getUser();
  const canEdit = user?.role === 'coopadmin' || user?.role === 'admin';

  return (
    <div className="min-h-screen bg-gray-50">
      <Navbar />
      <div className="container mx-auto px-4 py-8">
        <h1 className="text-3xl font-bold text-gray-900 mb-8">Deliveries</h1>

        <div className="bg-white rounded-lg shadow-md overflow-hidden">
          <table className="min-w-full divide-y divide-gray-200">
            <thead className="bg-gray-50">
              <tr>
                <th className="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">Location</th>
                <th className="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">Date</th>
                <th className="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">Status</th>
                <th className="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">Assigned To</th>
                <th className="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">Distance</th>
                {canEdit && (
                  <th className="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">Actions</th>
                )}
              </tr>
            </thead>
            <tbody className="bg-white divide-y divide-gray-200">
              {deliveries.map((delivery) => (
                <tr key={delivery.id}>
                  <td className="px-6 py-4 whitespace-nowrap text-sm text-gray-900">
                    {delivery.delivery_location}
                  </td>
                  <td className="px-6 py-4 whitespace-nowrap text-sm text-gray-500">
                    {new Date(delivery.delivery_date).toLocaleDateString()}
                  </td>
                  <td className="px-6 py-4 whitespace-nowrap">
                    <span className={`px-2 py-1 text-xs rounded-full ${
                      delivery.status === 'delivered' ? 'bg-green-100 text-green-800' :
                      delivery.status === 'in_transit' ? 'bg-blue-100 text-blue-800' :
                      delivery.status === 'assigned' ? 'bg-yellow-100 text-yellow-800' :
                      delivery.status === 'cancelled' ? 'bg-red-100 text-red-800' :
                      'bg-gray-100 text-gray-800'
                    }`}>
                      {delivery.status.replace('_', ' ')}
                    </span>
                  </td>
                  <td className="px-6 py-4 whitespace-nowrap text-sm text-gray-500">
                    {delivery.assigned_to ? (
                      farmers.find((f) => f.id === delivery.assigned_to)?.first_name || 'Unknown'
                    ) : '-'}
                  </td>
                  <td className="px-6 py-4 whitespace-nowrap text-sm text-gray-500">
                    {delivery.distance_km ? `${delivery.distance_km.toFixed(2)} km` : '-'}
                  </td>
                  {canEdit && (
                    <td className="px-6 py-4 whitespace-nowrap text-sm">
                      {editingDelivery === delivery.id ? (
                        <div className="flex gap-2">
                          <select
                            value={editForm.status}
                            onChange={(e) => setEditForm({ ...editForm, status: e.target.value })}
                            className="px-2 py-1 border border-gray-300 rounded text-xs"
                          >
                            <option value="pending">Pending</option>
                            <option value="assigned">Assigned</option>
                            <option value="in_transit">In Transit</option>
                            <option value="delivered">Delivered</option>
                            <option value="cancelled">Cancelled</option>
                          </select>
                          <select
                            value={editForm.assigned_to}
                            onChange={(e) => setEditForm({ ...editForm, assigned_to: e.target.value })}
                            className="px-2 py-1 border border-gray-300 rounded text-xs"
                          >
                            <option value="">Unassigned</option>
                            {farmers.map((farmer) => (
                              <option key={farmer.id} value={farmer.id}>
                                {farmer.first_name} {farmer.last_name}
                              </option>
                            ))}
                          </select>
                          <input
                            type="number"
                            step="0.01"
                            value={editForm.distance_km}
                            onChange={(e) => setEditForm({ ...editForm, distance_km: e.target.value })}
                            placeholder="Distance (km)"
                            className="w-20 px-2 py-1 border border-gray-300 rounded text-xs"
                          />
                          <button
                            onClick={() => handleUpdate(delivery.id)}
                            className="px-2 py-1 bg-green-600 text-white rounded text-xs hover:bg-green-700"
                          >
                            Save
                          </button>
                          <button
                            onClick={() => setEditingDelivery(null)}
                            className="px-2 py-1 bg-gray-600 text-white rounded text-xs hover:bg-gray-700"
                          >
                            Cancel
                          </button>
                        </div>
                      ) : (
                        <button
                          onClick={() => startEditing(delivery)}
                          className="text-primary-600 hover:text-primary-700"
                        >
                          Edit
                        </button>
                      )}
                    </td>
                  )}
                </tr>
              ))}
            </tbody>
          </table>
          {deliveries.length === 0 && (
            <div className="text-center py-12 text-gray-500">
              No deliveries yet.
            </div>
          )}
        </div>
      </div>
    </div>
  );
}

