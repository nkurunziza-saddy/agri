import { openai } from '@ai-sdk/openai';
import { streamText, convertToModelMessages, type UIMessage } from 'ai';
import { NextRequest } from 'next/server';

export const maxDuration = 30;

export async function POST(req: NextRequest) {
  try {
    const { messages } = await req.json();
    
    if (!messages || !Array.isArray(messages)) {
      return new Response(
        JSON.stringify({ error: 'Invalid request: messages array required' }),
        { status: 400, headers: { 'Content-Type': 'application/json' } }
      );
    }
    
    // Fetch available crops and harvest data
    const backendUrl = process.env.NEXT_PUBLIC_API_URL || 'http://localhost:3001';
    const authHeader = req.headers.get('Authorization') || '';
    
    const [cropsResponse, harvestStatsResponse] = await Promise.all([
      fetch(`${backendUrl}/api/crops`, {
        headers: {
          'Authorization': authHeader,
          'Content-Type': 'application/json',
        },
      }),
      fetch(`${backendUrl}/api/harvests/stats`, {
        headers: {
          'Authorization': authHeader,
          'Content-Type': 'application/json',
        },
      }),
    ]);
    
    const crops = cropsResponse.ok ? await cropsResponse.json() : [];
    const harvestStats = harvestStatsResponse.ok ? await harvestStatsResponse.json() : [];
    
    // Build context
    const cropsContext = crops.length > 0
      ? `Available crops: ${crops.map((c: any) => c.name).join(', ')}\n\n`
      : '';
    
    const performanceContext = harvestStats.length > 0
      ? `Top performing crops:\n${harvestStats.slice(0, 5).map((s: any) => `- ${s.crop_name}: ${s.total_quantity} ${s.harvest_count} harvests`).join('\n')}\n\n`
      : '';
    
    const systemPrompt = `You are an agricultural AI assistant helping Rwandan smallholder farmers choose optimal crops.
${cropsContext}${performanceContext}
Provide crop recommendations based on:
- Location and climate in Rwanda
- Current season
- Market demand
- Historical performance data
- Soil conditions typical for Rwanda

Give specific, actionable recommendations with reasoning.`;

    const result = streamText({
      model: openai('gpt-4o'),
      system: systemPrompt,
      messages: convertToModelMessages(messages as UIMessage[]),
      maxTokens: 1000,
    });

    return result.toUIMessageStreamResponse();
  } catch (error: any) {
    console.error('AI crop recommendations error:', error);
    return new Response(
      JSON.stringify({ error: 'Failed to generate crop recommendations' }),
      { status: 500, headers: { 'Content-Type': 'application/json' } }
    );
  }
}

