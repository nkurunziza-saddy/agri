'use client';

import { useEffect, useState } from 'react';
import { useRouter } from 'next/navigation';
import { marketplaceApi, purchaseRequestsApi } from '@/lib/api';
import { auth } from '@/lib/auth';
import Link from 'next/link';

interface MarketplaceListing {
  coop_id: string;
  coop_name: string;
  location?: string;
  crop_id: string;
  crop_name: string;
  available_quantity: number;
  unit: string;
}

export default function MarketplacePage() {
  const router = useRouter();
  const [listings, setListings] = useState<MarketplaceListing[]>([]);
  const [loading, setLoading] = useState(true);
  const [requestingListing, setRequestingListing] = useState<string | null>(null);
  const [requestForm, setRequestForm] = useState({
    quantity: '',
    requested_price_per_unit: '',
    delivery_location: '',
    delivery_date: '',
    notes: '',
  });

  useEffect(() => {
    loadListings();
  }, []);

  const loadListings = async () => {
    try {
      const response = await marketplaceApi.browse();
      setListings(response.data);
    } catch (error) {
      console.error('Failed to load marketplace:', error);
    } finally {
      setLoading(false);
    }
  };

  const handleRequestPurchase = async (listing: MarketplaceListing) => {
    if (!auth.isAuthenticated()) {
      router.push('/login');
      return;
    }

    if (auth.getUser()?.role !== 'buyer') {
      alert('Only buyers can make purchase requests');
      return;
    }

    try {
      await purchaseRequestsApi.create({
        coop_id: listing.coop_id,
        crop_id: listing.crop_id,
        quantity: parseFloat(requestForm.quantity),
        requested_price_per_unit: requestForm.requested_price_per_unit ? parseFloat(requestForm.requested_price_per_unit) : undefined,
        delivery_location: requestForm.delivery_location || undefined,
        delivery_date: requestForm.delivery_date || undefined,
        notes: requestForm.notes || undefined,
      });
      setRequestingListing(null);
      setRequestForm({
        quantity: '',
        requested_price_per_unit: '',
        delivery_location: '',
        delivery_date: '',
        notes: '',
      });
      alert('Purchase request submitted successfully!');
      router.push('/purchase-requests');
    } catch (error) {
      console.error('Failed to create purchase request:', error);
      alert('Failed to submit purchase request. Please try again.');
    }
  };

  if (loading) {
    return (
      <div className="min-h-screen flex items-center justify-center">
        <p className="text-gray-600">Loading marketplace...</p>
      </div>
    );
  }

  return (
    <div className="min-h-screen bg-gray-50 py-8">
      <div className="container mx-auto px-4">
        <div className="flex justify-between items-center mb-8">
          <h1 className="text-3xl font-bold text-gray-900">Marketplace</h1>
          <Link
            href="/"
            className="text-primary-600 hover:underline"
          >
            Back to home
          </Link>
        </div>

        {listings.length === 0 ? (
          <div className="bg-white rounded-lg shadow p-8 text-center">
            <p className="text-gray-600">No listings available at the moment.</p>
          </div>
        ) : (
          <div className="grid md:grid-cols-2 lg:grid-cols-3 gap-6">
            {listings.map((listing) => (
              <div
                key={`${listing.coop_id}-${listing.crop_id}`}
                className="bg-white rounded-lg shadow-md p-6 hover:shadow-lg transition-shadow"
              >
                <h2 className="text-xl font-semibold text-gray-900 mb-2">
                  {listing.crop_name}
                </h2>
                <p className="text-gray-600 mb-4">
                  <strong>Cooperative:</strong> {listing.coop_name}
                </p>
                {listing.location && (
                  <p className="text-gray-600 mb-4">
                    <strong>Location:</strong> {listing.location}
                  </p>
                )}
                <p className="text-lg font-medium text-primary-700 mb-4">
                  Available: {listing.available_quantity} {listing.unit}
                </p>
                {auth.isAuthenticated() && auth.getUser()?.role === 'buyer' && (
                  <div>
                    {requestingListing === `${listing.coop_id}-${listing.crop_id}` ? (
                      <div className="space-y-2">
                        <input
                          type="number"
                          step="0.01"
                          value={requestForm.quantity}
                          onChange={(e) => setRequestForm({ ...requestForm, quantity: e.target.value })}
                          placeholder="Quantity"
                          className="w-full px-3 py-2 border border-gray-300 rounded text-sm"
                        />
                        <input
                          type="number"
                          step="0.01"
                          value={requestForm.requested_price_per_unit}
                          onChange={(e) => setRequestForm({ ...requestForm, requested_price_per_unit: e.target.value })}
                          placeholder="Price per unit (RWF, optional)"
                          className="w-full px-3 py-2 border border-gray-300 rounded text-sm"
                        />
                        <input
                          type="text"
                          value={requestForm.delivery_location}
                          onChange={(e) => setRequestForm({ ...requestForm, delivery_location: e.target.value })}
                          placeholder="Delivery location"
                          className="w-full px-3 py-2 border border-gray-300 rounded text-sm"
                        />
                        <input
                          type="date"
                          value={requestForm.delivery_date}
                          onChange={(e) => setRequestForm({ ...requestForm, delivery_date: e.target.value })}
                          className="w-full px-3 py-2 border border-gray-300 rounded text-sm"
                        />
                        <div className="flex gap-2">
                          <button
                            onClick={() => handleRequestPurchase(listing)}
                            className="flex-1 px-4 py-2 bg-primary-600 text-white rounded hover:bg-primary-700 text-sm"
                          >
                            Submit
                          </button>
                          <button
                            onClick={() => {
                              setRequestingListing(null);
                              setRequestForm({
                                quantity: '',
                                requested_price_per_unit: '',
                                delivery_location: '',
                                delivery_date: '',
                                notes: '',
                              });
                            }}
                            className="px-4 py-2 bg-gray-300 text-gray-700 rounded hover:bg-gray-400 text-sm"
                          >
                            Cancel
                          </button>
                        </div>
                      </div>
                    ) : (
                      <button
                        onClick={() => setRequestingListing(`${listing.coop_id}-${listing.crop_id}`)}
                        className="w-full px-4 py-2 bg-primary-600 text-white rounded-lg hover:bg-primary-700 transition-colors"
                      >
                        Request Purchase
                      </button>
                    )}
                  </div>
                )}
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}

