'use client';

import { useState } from 'react';
import { useChat } from '@ai-sdk/react';
import { useRouter } from 'next/navigation';
import { auth } from '@/lib/auth';
import Navbar from '@/components/layout/Navbar';

type InsightType = 'yield' | 'price' | 'recommendations';

export default function AIInsightsPage() {
  const router = useRouter();
  const [insightType, setInsightType] = useState<InsightType>('yield');
  
  const yieldChat = useChat({
    api: '/api/ai/yield-predict',
    headers: {
      'Authorization': auth.getToken() ? `Bearer ${auth.getToken()}` : '',
    },
  });
  
  const priceChat = useChat({
    api: '/api/ai/price-forecast',
    headers: {
      'Authorization': auth.getToken() ? `Bearer ${auth.getToken()}` : '',
    },
  });
  
  const recommendationsChat = useChat({
    api: '/api/ai/crop-recommendations',
    headers: {
      'Authorization': auth.getToken() ? `Bearer ${auth.getToken()}` : '',
    },
  });

  const currentChat = insightType === 'yield' ? yieldChat 
    : insightType === 'price' ? priceChat 
    : recommendationsChat;

  if (!auth.isAuthenticated()) {
    router.push('/login');
    return null;
  }

  const handleSubmit = (e: React.FormEvent<HTMLFormElement>) => {
    e.preventDefault();
    const formData = new FormData(e.currentTarget);
    const input = formData.get('input') as string;
    if (input) {
      currentChat.sendMessage({ text: input });
      e.currentTarget.reset();
    }
  };

  return (
    <div className="min-h-screen bg-gray-50">
      <Navbar />
      <div className="container mx-auto px-4 py-8">
        <h1 className="text-3xl font-bold text-gray-900 mb-8">AI Insights</h1>

        <div className="mb-6 flex gap-4 border-b border-gray-200">
          <button
            onClick={() => setInsightType('yield')}
            className={`px-6 py-2 font-medium ${
              insightType === 'yield'
                ? 'border-b-2 border-primary-600 text-primary-600'
                : 'text-gray-600 hover:text-gray-900'
            }`}
          >
            Yield Prediction
          </button>
          <button
            onClick={() => setInsightType('price')}
            className={`px-6 py-2 font-medium ${
              insightType === 'price'
                ? 'border-b-2 border-primary-600 text-primary-600'
                : 'text-gray-600 hover:text-gray-900'
            }`}
          >
            Price Forecast
          </button>
          <button
            onClick={() => setInsightType('recommendations')}
            className={`px-6 py-2 font-medium ${
              insightType === 'recommendations'
                ? 'border-b-2 border-primary-600 text-primary-600'
                : 'text-gray-600 hover:text-gray-900'
            }`}
          >
            Crop Recommendations
          </button>
        </div>

        <div className="bg-white rounded-lg shadow-md p-6 mb-6">
          <div className="space-y-4 max-h-96 overflow-y-auto mb-4">
            {currentChat.messages.length === 0 && (
              <div className="text-gray-500 text-center py-8">
                <p className="mb-2">
                  {insightType === 'yield' && 'Ask about yield predictions based on historical data'}
                  {insightType === 'price' && 'Ask about price forecasts for crops'}
                  {insightType === 'recommendations' && 'Ask for crop recommendations based on location and season'}
                </p>
              </div>
            )}
            {currentChat.messages.map((message) => (
              <div
                key={message.id}
                className={`flex ${message.role === 'user' ? 'justify-end' : 'justify-start'}`}
              >
                <div
                  className={`max-w-3xl rounded-lg p-4 ${
                    message.role === 'user'
                      ? 'bg-primary-600 text-white'
                      : 'bg-gray-100 text-gray-900'
                  }`}
                >
                  <div className="font-medium mb-1">
                    {message.role === 'user' ? 'You' : 'AI Assistant'}
                  </div>
                  <div className="whitespace-pre-wrap">
                    {message.parts.map((part, i) => {
                      if (part.type === 'text') {
                        return <span key={`${message.id}-${i}`}>{part.text}</span>;
                      }
                      return null;
                    })}
                  </div>
                </div>
              </div>
            ))}
            {currentChat.isLoading && (
              <div className="flex justify-start">
                <div className="bg-gray-100 rounded-lg p-4">
                  <div className="flex gap-2">
                    <div className="w-2 h-2 bg-gray-400 rounded-full animate-bounce" style={{ animationDelay: '0ms' }}></div>
                    <div className="w-2 h-2 bg-gray-400 rounded-full animate-bounce" style={{ animationDelay: '150ms' }}></div>
                    <div className="w-2 h-2 bg-gray-400 rounded-full animate-bounce" style={{ animationDelay: '300ms' }}></div>
                  </div>
                </div>
              </div>
            )}
          </div>

          <form onSubmit={handleSubmit} className="flex gap-2">
            <input
              name="input"
              type="text"
              placeholder={
                insightType === 'yield'
                  ? 'Ask: "What will my maize yield be this season?"'
                  : insightType === 'price'
                  ? 'Ask: "What price can I expect for tomatoes next month?"'
                  : 'Ask: "What crops should I plant in Kigali this season?"'
              }
              className="flex-1 px-4 py-2 border border-gray-300 rounded-lg focus:ring-2 focus:ring-primary-500 focus:border-transparent"
              disabled={currentChat.isLoading}
            />
            <button
              type="submit"
              disabled={currentChat.isLoading}
              className="px-6 py-2 bg-primary-600 text-white rounded-lg hover:bg-primary-700 transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
            >
              Send
            </button>
          </form>
        </div>

        <div className="bg-blue-50 border border-blue-200 rounded-lg p-4">
          <h3 className="font-semibold text-blue-900 mb-2">How it works</h3>
          <p className="text-sm text-blue-800">
            The AI analyzes your historical harvest and sales data to provide personalized insights.
            {insightType === 'yield' && ' Ask questions about expected yields based on past performance.'}
            {insightType === 'price' && ' Get price forecasts based on market trends and your sales history.'}
            {insightType === 'recommendations' && ' Receive crop recommendations tailored to your location and season.'}
          </p>
        </div>
      </div>
    </div>
  );
}

