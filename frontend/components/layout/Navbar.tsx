'use client';

import Link from 'next/link';
import { useRouter } from 'next/navigation';
import { auth } from '@/lib/auth';
import { useEffect, useState } from 'react';
import type { User } from '@/lib/auth';

export default function Navbar() {
  const router = useRouter();
  const [user, setUser] = useState<User | null>(null);

  useEffect(() => {
    setUser(auth.getUser());
  }, []);

  const handleLogout = () => {
    auth.logout();
    router.push('/');
  };

  if (!user) {
    return null;
  }

  return (
    <nav className="bg-white shadow-md">
      <div className="container mx-auto px-4">
        <div className="flex justify-between items-center h-16">
          <Link href="/dashboard" className="text-xl font-bold text-primary-700">
            AgaciroNet
          </Link>
          <div className="flex items-center gap-4">
            <Link
              href="/dashboard"
              className="text-gray-700 hover:text-primary-600"
            >
              Dashboard
            </Link>
            <Link
              href="/harvests"
              className="text-gray-700 hover:text-primary-600"
            >
              Harvests
            </Link>
            <Link
              href="/sales"
              className="text-gray-700 hover:text-primary-600"
            >
              Sales
            </Link>
            <Link
              href="/analytics"
              className="text-gray-700 hover:text-primary-600"
            >
              Analytics
            </Link>
            <Link
              href="/ai-insights"
              className="text-gray-700 hover:text-primary-600"
            >
              AI Insights
            </Link>
            <Link
              href="/purchase-requests"
              className="text-gray-700 hover:text-primary-600"
            >
              Requests
            </Link>
            <Link
              href="/deliveries"
              className="text-gray-700 hover:text-primary-600"
            >
              Deliveries
            </Link>
            <span className="text-gray-500">|</span>
            <span className="text-sm text-gray-600">{user.email}</span>
            <button
              onClick={handleLogout}
              className="text-red-600 hover:text-red-700"
            >
              Logout
            </button>
          </div>
        </div>
      </div>
    </nav>
  );
}

