'use client';

import { useEffect, useState } from 'react';
import { useRouter } from 'next/navigation';
import { auth } from '@/lib/auth';
import { analyticsApi, harvestsApi } from '@/lib/api';
import Navbar from '@/components/layout/Navbar';
import { BarChart, Bar, XAxis, YAxis, CartesianGrid, Tooltip, Legend, ResponsiveContainer, PieChart, Pie, Cell } from 'recharts';

interface EarningsByFarmer {
  farmer_id: string;
  farmer_name: string;
  total_earnings: number;
  payment_count: number;
}

interface HarvestStats {
  total_quantity: number;
  crop_id: string;
  crop_name: string;
  harvest_count: number;
}

const COLORS = ['#22c55e', '#16a34a', '#15803d', '#166534', '#14532d'];

export default function AnalyticsPage() {
  const router = useRouter();
  const [earnings, setEarnings] = useState<EarningsByFarmer[]>([]);
  const [harvestStats, setHarvestStats] = useState<HarvestStats[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    if (!auth.isAuthenticated()) {
      router.push('/login');
      return;
    }

    loadAnalytics();
  }, [router]);

  const loadAnalytics = async () => {
    try {
      const [earningsRes, statsRes] = await Promise.all([
        analyticsApi.getEarnings(),
        harvestsApi.getStats(),
      ]);
      setEarnings(earningsRes.data);
      setHarvestStats(statsRes.data);
    } catch (error) {
      console.error('Failed to load analytics:', error);
    } finally {
      setLoading(false);
    }
  };

  if (loading) {
    return (
      <div className="min-h-screen bg-gray-50">
        <Navbar />
        <div className="container mx-auto px-4 py-8">
          <p className="text-gray-600">Loading analytics...</p>
        </div>
      </div>
    );
  }

  return (
    <div className="min-h-screen bg-gray-50">
      <Navbar />
      <div className="container mx-auto px-4 py-8">
        <h1 className="text-3xl font-bold text-gray-900 mb-8">Analytics</h1>

        <div className="grid md:grid-cols-2 gap-6 mb-8">
          <div className="bg-white rounded-lg shadow-md p-6">
            <h2 className="text-xl font-semibold text-gray-900 mb-4">Harvests by Crop</h2>
            {harvestStats.length > 0 ? (
              <ResponsiveContainer width="100%" height={300}>
                <PieChart>
                  <Pie
                    data={harvestStats.map((stat) => ({
                      name: stat.crop_name,
                      value: stat.total_quantity,
                    }))}
                    cx="50%"
                    cy="50%"
                    labelLine={false}
                    label={({ name, percent }) => `${name} ${(percent * 100).toFixed(0)}%`}
                    outerRadius={80}
                    fill="#8884d8"
                    dataKey="value"
                  >
                    {harvestStats.map((_, index) => (
                      <Cell key={`cell-${index}`} fill={COLORS[index % COLORS.length]} />
                    ))}
                  </Pie>
                  <Tooltip />
                </PieChart>
              </ResponsiveContainer>
            ) : (
              <p className="text-gray-500 text-center py-12">No harvest data available</p>
            )}
          </div>

          <div className="bg-white rounded-lg shadow-md p-6">
            <h2 className="text-xl font-semibold text-gray-900 mb-4">Farmer Earnings</h2>
            {earnings.length > 0 ? (
              <ResponsiveContainer width="100%" height={300}>
                <BarChart data={earnings.slice(0, 10)}>
                  <CartesianGrid strokeDasharray="3 3" />
                  <XAxis
                    dataKey="farmer_name"
                    angle={-45}
                    textAnchor="end"
                    height={100}
                    interval={0}
                  />
                  <YAxis />
                  <Tooltip
                    formatter={(value: number) => `RWF ${value.toLocaleString()}`}
                  />
                  <Legend />
                  <Bar dataKey="total_earnings" fill="#22c55e" name="Total Earnings" />
                </BarChart>
              </ResponsiveContainer>
            ) : (
              <p className="text-gray-500 text-center py-12">No earnings data available</p>
            )}
          </div>
        </div>

        <div className="bg-white rounded-lg shadow-md p-6">
          <h2 className="text-xl font-semibold text-gray-900 mb-4">Top Crops by Quantity</h2>
          <div className="space-y-2">
            {harvestStats.slice(0, 10).map((stat) => (
              <div key={stat.crop_id} className="flex justify-between items-center">
                <span className="text-gray-700">{stat.crop_name}</span>
                <span className="font-medium text-gray-900">
                  {stat.total_quantity.toFixed(2)} ({stat.harvest_count} harvests)
                </span>
              </div>
            ))}
          </div>
        </div>
      </div>
    </div>
  );
}

