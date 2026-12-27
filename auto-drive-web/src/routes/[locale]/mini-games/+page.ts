import { redirect } from '@sveltejs/kit';

// MINI GAMES opens on its first game.
export const load = ({ params }: { params: { locale: string } }) => {
  redirect(307, `/${params.locale}/mini-games/line-follower`);
};
