'use client';

import { useEffect, useState } from 'react';
import { useRouter } from 'next/navigation';
import { auth } from '@/lib/auth';
import { analyticsApi } from '@/lib/api';
import Navbar from '@/components/layout/Navbar';
import Link from 'next/link';

interface AnalyticsSummary {
  total_harvests: number;
  total_sales: number;
  total_farmers: number;
  recent_harvests: Array<{
    id: string;
    crop_name: string;
    quantity: number;
    harvest_date: string;
    farmer_name: string;
  }>;
  top_crops: Array<{
    crop_id: string;
    crop_name: string;
    total_quantity: number;
    unit: string;
  }>;
}

export default function DashboardPage() {
  const router = useRouter();
  const [summary, setSummary] = useState<AnalyticsSummary | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    if (!auth.isAuthenticated()) {
      router.push('/login');
      return;
    }

    loadSummary();
  }, [router]);

  const loadSummary = async () => {
    try {
      const response = await analyticsApi.getSummary();
      setSummary(response.data);
    } catch (error) {
      console.error('Failed to load summary:', error);
    } finally {
      setLoading(false);
    }
  };

  if (loading) {
    return (
      <div className="min-h-screen bg-gray-50">
        <Navbar />
        <div className="container mx-auto px-4 py-8">
          <p className="text-gray-600">Loading dashboard...</p>
        </div>
      </div>
    );
  }

  return (
    <div className="min-h-screen bg-gray-50">
      <Navbar />
      <div className="container mx-auto px-4 py-8">
        <h1 className="text-3xl font-bold text-gray-900 mb-8">Dashboard</h1>

        <div className="grid md:grid-cols-3 gap-6 mb-8">
          <div className="bg-white rounded-lg shadow-md p-6">
            <h2 className="text-lg font-semibold text-gray-700 mb-2">Total Harvests</h2>
            <p className="text-3xl font-bold text-primary-600">{summary?.total_harvests || 0}</p>
          </div>
          <div className="bg-white rounded-lg shadow-md p-6">
            <h2 className="text-lg font-semibold text-gray-700 mb-2">Total Sales</h2>
            <p className="text-3xl font-bold text-green-600">
              {summary?.total_sales ? `RWF ${summary.total_sales.toLocaleString()}` : 'RWF 0'}
            </p>
          </div>
          <div className="bg-white rounded-lg shadow-md p-6">
            <h2 className="text-lg font-semibold text-gray-700 mb-2">Total Farmers</h2>
            <p className="text-3xl font-bold text-blue-600">{summary?.total_farmers || 0}</p>
          </div>
        </div>

        <div className="grid md:grid-cols-2 gap-6 mb-8">
          <div className="bg-white rounded-lg shadow-md p-6">
            <h2 className="text-xl font-semibold text-gray-900 mb-4">Top Crops</h2>
            <div className="space-y-2">
              {summary?.top_crops.slice(0, 5).map((crop) => (
                <div key={crop.crop_id} className="flex justify-between items-center">
                  <span className="text-gray-700">{crop.crop_name}</span>
                  <span className="font-medium text-gray-900">
                    {crop.total_quantity.toFixed(2)} {crop.unit}
                  </span>
                </div>
              ))}
            </div>
          </div>

          <div className="bg-white rounded-lg shadow-md p-6">
            <h2 className="text-xl font-semibold text-gray-900 mb-4">Recent Harvests</h2>
            <div className="space-y-3">
              {summary?.recent_harvests.slice(0, 5).map((harvest) => (
                <div key={harvest.id} className="border-b pb-2">
                  <div className="flex justify-between items-start">
                    <div>
                      <p className="font-medium text-gray-900">{harvest.crop_name}</p>
                      <p className="text-sm text-gray-600">{harvest.farmer_name}</p>
                    </div>
                    <div className="text-right">
                      <p className="font-medium text-gray-900">{harvest.quantity}</p>
                      <p className="text-xs text-gray-500">
                        {new Date(harvest.harvest_date).toLocaleDateString()}
                      </p>
                    </div>
                  </div>
                </div>
              ))}
            </div>
          </div>
        </div>

        <div className="flex gap-4">
          <Link
            href="/harvests"
            className="px-6 py-3 bg-primary-600 text-white rounded-lg hover:bg-primary-700 transition-colors"
          >
            View All Harvests
          </Link>
          <Link
            href="/sales"
            className="px-6 py-3 bg-green-600 text-white rounded-lg hover:bg-green-700 transition-colors"
          >
            View All Sales
          </Link>
          <Link
            href="/analytics"
            className="px-6 py-3 bg-blue-600 text-white rounded-lg hover:bg-blue-700 transition-colors"
          >
            View Analytics
          </Link>
        </div>
      </div>
    </div>
  );
}

