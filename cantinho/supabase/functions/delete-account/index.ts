// Apaga a conta de quem chama, e só ela: o id vem do JWT validado, nunca do pedido.
import { createClient } from 'jsr:@supabase/supabase-js@2'

const admin = createClient(Deno.env.get('SUPABASE_URL')!, Deno.env.get('SUPABASE_SERVICE_ROLE_KEY')!, {
  auth: { persistSession: false },
})

// Os arquivos não caem em cascata com o usuário.
async function removeImages(user: string): Promise<boolean> {
  const bucket = admin.storage.from('images')
  for (;;) {
    const { data, error } = await bucket.list(user, { limit: 1000 })
    if (error) return false
    if (data.length === 0) return true
    const removed = await bucket.remove(data.map((file) => `${user}/${file.name}`))
    if (removed.error || removed.data.length === 0) return false
  }
}

Deno.serve(async (request) => {
  if (request.method !== 'POST') return new Response(null, { status: 405 })
  const token = request.headers.get('authorization')?.match(/^Bearer (.+)$/i)?.[1]
  if (!token) return new Response(null, { status: 401 })
  const { data, error } = await admin.auth.getUser(token)
  if (error || !data.user) return new Response(null, { status: 401 })
  if (!(await removeImages(data.user.id))) return new Response(null, { status: 500 })
  const result = await admin.auth.admin.deleteUser(data.user.id)
  return new Response(null, { status: result.error ? 500 : 204 })
})
