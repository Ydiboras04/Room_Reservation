import { BrowserRouter, Navigate, Route, Routes } from 'react-router'
import { MainLayout } from './layouts/MainLayout'
import { ProfileRequired } from './layouts/ProfileRequired'
import { Login } from './pages/Login'
import { MyBookings } from './pages/MyBookings'
import { NewBooking } from './pages/NewBooking'
import { Requests } from './pages/Requests'
import { Rooms } from './pages/Rooms'

export default function App() {
  return (
    <BrowserRouter>
      <Routes>
        <Route path="/login" element={<Login />} />
        <Route element={<MainLayout />}>
          {/* Public, like GET /rooms in the API. */}
          <Route path="/rooms" element={<Rooms />} />
          <Route element={<ProfileRequired />}>
            <Route path="/book" element={<NewBooking />} />
            <Route path="/my-bookings" element={<MyBookings />} />
            <Route path="/requests" element={<Requests />} />
          </Route>
        </Route>
        <Route path="*" element={<Navigate to="/rooms" replace />} />
      </Routes>
    </BrowserRouter>
  )
}
