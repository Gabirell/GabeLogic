-- Made from this entity's Logic graph.

function start(self)
    -- On start
    local t1 = gabe.find("#7" --[[Thing 7]])
    if t1 then self.yaw = math.deg(math.atan(t1.x - self.x, t1.z - self.z)) end
end
