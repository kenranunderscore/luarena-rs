local m = {}

local s = nil
-- FIXME: constants/global values from API!
local CHARACTER_RADIUS = 25.0
local WALL_PROXIMITY = CHARACTER_RADIUS + 5.0
local WIDTH = 1600
local HEIGHT = 1200

local Wall = {
   North = 0,
   East = 1,
   South = 2,
   West = 3,
}
local moving
local goal_wall

function next_wall(wall)
   if wall == Wall.North then
      return Wall.West
   elseif wall == Wall.West then
      return Wall.South
   elseif wall == Wall.South then
      return Wall.East
   else
      return Wall.North
   end
end

function turn()
   return me.turn(-math.pi / 2.0)
end

function m.on_round_started()
   goal_wall = Wall.North
   moving = false
end

function m.on_tick(tick, state)
   s = state
   commands = { }

   if tick == 0 then
      return { me.turn(utils.normalize_relative_angle(-state.heading - math.pi / 2.0)) }
   end

   if state.turn_remaining == 0.0 and state.distance_remaining == 0.0 then
      if goal_wall == Wall.North then
         if moving then
            commands = { turn() }
         else
            commands = { me.move_right(state.y - WALL_PROXIMITY) }
         end
      elseif goal_wall == Wall.West then
         if moving then
            commands = { turn() }
         else
            commands = { me.move_right(state.x - WALL_PROXIMITY) }
         end
      elseif goal_wall == Wall.South then
         if moving then
            commands = { turn() }
         else
            commands = { me.move_right(HEIGHT - state.y - WALL_PROXIMITY) }
         end
      else
         if moving then
            commands = { turn() }
         else
            commands = { me.move_right(WIDTH - state.x - WALL_PROXIMITY) }
         end
      end

      moving = not moving
      if moving then
         goal_wall = next_wall(goal_wall)
      end
   end

   return commands
end

function m.on_enemy_seen(name, p)
   angle = math.atan(p.y - s.y, p.x - s.x) + math.pi / 2
   a = utils.normalize_relative_angle(angle - s.heading)
   if math.abs(a) < 0.02 and s.attack_cooldown == 0 then
      me.log("angle = " .. a)
      return { me.attack() }
   end
end

return m
