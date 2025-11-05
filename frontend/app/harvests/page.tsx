'use client';

import { useEffect, useState } from 'react';
import { useRouter } from 'next/navigation';
import { auth } from '@/lib/auth';
import { harvestsApi, cropsApi, farmersApi } from '@/lib/api';
import Navbar from '@/components/layout/Navbar';

interface Harvest {
  id: string;
  farmer_id: string;
  crop_id: string;
  quantity: number;
  harvest_date: string;
  notes?: string;
}

interface Crop {
  id: string;
  name: string;
  unit: string;
}

export default function HarvestsPage() {
  const router = useRouter();
  const [harvests, setHarvests] = useState<Harvest[]>([]);
  const [crops, setCrops] = useState<Crop[]>([]);
  const [farmerId, setFarmerId] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);
  const [showForm, setShowForm] = useState(false);
  const [formData, setFormData] = useState({
    crop_id: '',
    quantity: '',
    notes: '',
  });

  useEffect(() => {
    if (!auth.isAuthenticated()) {
      router.push('/login');
      return;
    }

    loadData();
    loadFarmerId();
  }, [router]);

  const loadData = async () => {
    try {
      const [harvestsRes, cropsRes] = await Promise.all([
        harvestsApi.list(),
        cropsApi.list(),
      ]);
      setHarvests(harvestsRes.data);
      setCrops(cropsRes.data);
    } catch (error) {
      console.error('Failed to load data:', error);
    } finally {
      setLoading(false);
    }
  };

  const loadFarmerId = async () => {
    try {
      const user = auth.getUser();
      if (!user) return;

      // Fetch farmer profile to get farmer_id
      const farmersRes = await farmersApi.list();
      const farmers = farmersRes.data;
      const farmer = farmers.find((f: any) => f.user_id === user.id);
      
      if (farmer) {
        setFarmerId(farmer.id);
      } else {
        console.error('Farmer profile not found for user');
      }
    } catch (error) {
      console.error('Failed to load farmer ID:', error);
    }
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    
    if (!farmerId) {
      alert('Farmer profile not found. Please contact your co-op admin.');
      return;
    }

    try {
      await harvestsApi.create({
        farmer_id: farmerId,
        crop_id: formData.crop_id,
        quantity: parseFloat(formData.quantity),
        notes: formData.notes || undefined,
      });
      setShowForm(false);
      setFormData({ crop_id: '', quantity: '', notes: '' });
      loadData();
    } catch (error) {
      console.error('Failed to create harvest:', error);
      alert('Failed to create harvest. Please try again.');
    }
  };

  if (loading) {
    return (
      <div className="min-h-screen bg-gray-50">
        <Navbar />
        <div className="container mx-auto px-4 py-8">
          <p className="text-gray-600">Loading harvests...</p>
        </div>
      </div>
    );
  }

  return (
    <div className="min-h-screen bg-gray-50">
      <Navbar />
      <div className="container mx-auto px-4 py-8">
        <div className="flex justify-between items-center mb-8">
          <h1 className="text-3xl font-bold text-gray-900">Harvests</h1>
          <button
            onClick={() => setShowForm(!showForm)}
            className="px-6 py-2 bg-primary-600 text-white rounded-lg hover:bg-primary-700 transition-colors"
          >
            {showForm ? 'Cancel' : 'Add Harvest'}
          </button>
        </div>

        {showForm && (
          <form onSubmit={handleSubmit} className="bg-white rounded-lg shadow-md p-6 mb-8">
            <div className="grid md:grid-cols-2 gap-4">
              <div>
                <label className="block text-sm font-medium text-gray-700 mb-2">
                  Crop
                </label>
                <select
                  value={formData.crop_id}
                  onChange={(e) => setFormData({ ...formData, crop_id: e.target.value })}
                  required
                  className="w-full px-4 py-2 border border-gray-300 rounded-lg"
                >
                  <option value="">Select a crop</option>
                  {crops.map((crop) => (
                    <option key={crop.id} value={crop.id}>
                      {crop.name}
                    </option>
                  ))}
                </select>
              </div>
              <div>
                <label className="block text-sm font-medium text-gray-700 mb-2">
                  Quantity
                </label>
                <input
                  type="number"
                  step="0.01"
                  value={formData.quantity}
                  onChange={(e) => setFormData({ ...formData, quantity: e.target.value })}
                  required
                  className="w-full px-4 py-2 border border-gray-300 rounded-lg"
                />
              </div>
              <div className="md:col-span-2">
                <label className="block text-sm font-medium text-gray-700 mb-2">
                  Notes
                </label>
                <textarea
                  value={formData.notes}
                  onChange={(e) => setFormData({ ...formData, notes: e.target.value })}
                  className="w-full px-4 py-2 border border-gray-300 rounded-lg"
                  rows={3}
                />
              </div>
            </div>
            <button
              type="submit"
              className="mt-4 px-6 py-2 bg-primary-600 text-white rounded-lg hover:bg-primary-700 transition-colors"
            >
              Save Harvest
            </button>
          </form>
        )}

        <div className="bg-white rounded-lg shadow-md overflow-hidden">
          <table className="min-w-full divide-y divide-gray-200">
            <thead className="bg-gray-50">
              <tr>
                <th className="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">Crop</th>
                <th className="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">Quantity</th>
                <th className="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">Date</th>
                <th className="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">Notes</th>
              </tr>
            </thead>
            <tbody className="bg-white divide-y divide-gray-200">
              {harvests.map((harvest) => {
                const crop = crops.find((c) => c.id === harvest.crop_id);
                return (
                  <tr key={harvest.id}>
                    <td className="px-6 py-4 whitespace-nowrap text-sm font-medium text-gray-900">
                      {crop?.name || 'Unknown'}
                    </td>
                    <td className="px-6 py-4 whitespace-nowrap text-sm text-gray-500">
                      {harvest.quantity}
                    </td>
                    <td className="px-6 py-4 whitespace-nowrap text-sm text-gray-500">
                      {new Date(harvest.harvest_date).toLocaleDateString()}
                    </td>
                    <td className="px-6 py-4 text-sm text-gray-500">
                      {harvest.notes || '-'}
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
          {harvests.length === 0 && (
            <div className="text-center py-12 text-gray-500">
              No harvests recorded yet.
            </div>
          )}
        </div>
      </div>
    </div>
  );
}

